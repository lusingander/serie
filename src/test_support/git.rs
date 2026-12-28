use std::{path::Path, process::Command};

use jiff::{civil::Date, tz::TimeZone, Timestamp};

pub struct GitRepository<'a> {
    path: &'a Path,
    author_name: String,
    author_email: String,
    committer_name: String,
    committer_email: String,
}

impl<'a> GitRepository<'a> {
    pub fn new(path: &'a Path) -> GitRepository<'a> {
        GitRepository {
            path,
            author_name: "Author Name".to_string(),
            author_email: "author@example.com".to_string(),
            committer_name: "Committer Name".to_string(),
            committer_email: "committer@example.com".to_string(),
        }
    }

    pub fn with_identities(
        mut self,
        author_name: &str,
        author_email: &str,
        committer_name: &str,
        committer_email: &str,
    ) -> Self {
        self.author_name = author_name.to_string();
        self.author_email = author_email.to_string();
        self.committer_name = committer_name.to_string();
        self.committer_email = committer_email.to_string();
        self
    }

    pub fn init(&self) {
        self.run(&["init", "-b", "master"], "");
    }

    pub fn commit(&self, message: &str, date: &str) {
        let datetime_str = parse_date(date).to_string();
        self.run(&["commit", "--allow-empty", "-m", message], &datetime_str);
    }

    pub fn checkout(&self, branch_name: &str) {
        self.run(&["checkout", branch_name], "");
    }

    pub fn checkout_b(&self, branch_name: &str) {
        self.run(&["checkout", "-b", branch_name], "");
    }

    pub fn checkout_orphan(&self, branch_name: &str) {
        self.run(&["checkout", "--orphan", branch_name], "");
    }

    pub fn merge(&self, branch_names: &[&str], date: &str) {
        let datetime_str = parse_date(date).to_string();
        let mut args = vec!["merge", "--no-ff", "--no-log"];
        args.extend_from_slice(branch_names);
        self.run(&args, &datetime_str);
    }

    pub fn branch_d(&self, branch_name: &str) {
        self.run(&["branch", "-D", branch_name], "");
    }

    pub fn stash(&self, date: &str) {
        let dummy_file_path = self.path.join("stash.txt");
        std::fs::File::create(dummy_file_path).unwrap();

        let datetime_str = parse_date(date).to_string();
        self.run(&["stash", "--include-untracked"], &datetime_str);
    }

    pub fn rev_parse_head(&self) -> String {
        let output = self.run(&["rev-parse", "HEAD"], "");
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }

    pub fn log(&self) {
        let output = self.run(&["log", "--pretty=format:%h %s", "--graph", "--all"], "");
        println!("{}", String::from_utf8(output.stdout).unwrap())
    }

    fn run(&self, args: &[&str], datetime_str: &str) -> std::process::Output {
        let output = Command::new("git")
            .args(args)
            .current_dir(self.path)
            .env("GIT_AUTHOR_NAME", &self.author_name)
            .env("GIT_AUTHOR_EMAIL", &self.author_email)
            .env("GIT_AUTHOR_DATE", datetime_str)
            .env("GIT_COMMITTER_NAME", &self.committer_name)
            .env("GIT_COMMITTER_EMAIL", &self.committer_email)
            .env("GIT_COMMITTER_DATE", datetime_str)
            .env("GIT_CONFIG_NOSYSTEM", "true")
            // Git's merge helpers need a real home directory. Keep user config out of the fixture.
            .env("HOME", self.path)
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("GIT_CONFIG_GLOBAL")
            .output()
            .unwrap_or_else(|error| panic!("failed to execute git {}: {error}", args.join(" ")));

        assert!(
            output.status.success(),
            "git {} failed with {}\nstdout:\n{}\nstderr:\n{}",
            args.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );

        output
    }
}

fn parse_date(date: &str) -> Timestamp {
    date.parse::<Date>()
        .unwrap()
        .at(1, 2, 3, 0)
        .to_zoned_datetime(TimeZone::UTC)
        .unwrap()
        .timestamp()
}
