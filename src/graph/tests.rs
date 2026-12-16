mod snapshot;

use jiff::{civil::date, ToSpan};
use rstest::rstest;
use rustc_hash::{FxHashMap, FxHashSet};
use snapshot::{assert_graph_snapshots, copy_git_dir, GenerateGraphOption};

use crate::{git, graph, test_support::git::GitRepository};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn straight_001() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    let mut base_date = date(2024, 1, 1);
    for i in 1..=100 {
        let msg = &format!("{i:03}");
        let date = &base_date.to_string();
        git.commit(msg, date);
        base_date = base_date.checked_add(1.day()).unwrap();
    }

    git.log();

    let options = &[GenerateGraphOption::new(
        "straight_001",
        git::SortCommit::Chronological,
        graph::GraphStyle::Rounded,
    )];

    copy_git_dir(repo_path, "straight_001");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_001() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout("master");
    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.checkout_b("20");
    git.commit("021", "2024-02-02");

    git.checkout("master");
    git.checkout_b("30");
    git.commit("031", "2024-02-03");

    git.checkout("master");
    git.checkout_b("40");
    git.commit("041", "2024-02-04");

    git.checkout("master");
    git.checkout_b("50");
    git.commit("051", "2024-02-05");

    git.checkout("10");
    git.commit("012", "2024-02-06");

    git.checkout("20");
    git.commit("022", "2024-02-07");

    git.checkout("30");
    git.commit("032", "2024-02-08");

    git.checkout("40");
    git.commit("042", "2024-02-09");

    git.checkout("50");
    git.commit("052", "2024-02-10");

    git.checkout("master");
    git.merge(&["10"], "2024-03-01");
    git.merge(&["20"], "2024-03-02");
    git.merge(&["30"], "2024-03-03");
    git.merge(&["40"], "2024-03-04");
    git.merge(&["50"], "2024-03-05");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_001_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_001_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_001_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
        GenerateGraphOption::new(
            "branch_001_curved",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        ),
        GenerateGraphOption::new(
            "branch_001_rounded_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "branch_001_angular_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "branch_001_curved_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "branch_001_max_count",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_max_count(10),
    ];

    copy_git_dir(repo_path, "branch_001");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_002() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout("master");
    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.checkout_b("20");
    git.commit("021", "2024-02-02");

    git.checkout_b("30");
    git.commit("031", "2024-02-03");

    git.checkout("10");
    git.commit("012", "2024-02-04");

    git.checkout("20");
    git.commit("022", "2024-02-05");

    git.checkout("10");
    git.checkout_b("40");
    git.commit("041", "2024-02-06");

    git.checkout("20");
    git.checkout_b("50");
    git.commit("51", "2024-02-07");

    git.checkout("30");
    git.commit("032", "2024-02-08");

    git.checkout("master");
    git.merge(&["40"], "2024-03-01");

    git.checkout("20");
    git.commit("023", "2024-03-02");

    git.checkout("master");
    git.merge(&["20"], "2024-03-03");

    git.checkout("10");
    git.commit("013", "2024-03-04");

    git.checkout("master");
    git.merge(&["10"], "2024-03-05");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_002_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_002_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_002_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
        GenerateGraphOption::new(
            "branch_002_max_count",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_max_count(5),
    ];

    copy_git_dir(repo_path, "branch_002");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_003() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.checkout_b("20");
    git.checkout_b("30");

    git.checkout("master");
    git.commit("002", "2024-01-02");

    git.checkout("10");
    git.commit("011", "2024-02-01");
    git.commit("012", "2024-02-02");

    git.checkout("20");
    git.commit("021", "2024-02-03");

    git.checkout("30");
    git.commit("031", "2024-02-04");

    git.checkout("20");
    git.commit("022", "2024-02-05");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_003_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_003_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_003_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
        GenerateGraphOption::new(
            "branch_003_curved",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        ),
        GenerateGraphOption::new(
            "branch_003_rounded_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "branch_003_angular_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "branch_003_curved_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_antialias(),
    ];

    copy_git_dir(repo_path, "branch_003");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_004() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.merge(&["10"], "2024-02-02");

    git.checkout_b("20");
    git.commit("021", "2024-02-03");

    git.checkout("master");
    git.merge(&["20"], "2024-02-04");

    git.commit("002", "2024-02-05");

    git.checkout_b("30");
    git.checkout_b("40");
    git.checkout_b("50");

    git.checkout("30");
    git.commit("031", "2024-03-01");

    git.checkout("40");
    git.commit("041", "2024-03-02");

    git.checkout("50");
    git.commit("051", "2024-03-03");

    git.checkout("master");
    git.merge(&["40"], "2024-03-04");

    git.checkout_b("60");
    git.commit("061", "2024-04-01");

    git.checkout("50");
    git.commit("052", "2024-04-02");

    git.checkout("30");
    git.commit("032", "2024-04-03");

    git.checkout("master");
    git.commit("003", "2024-04-04");

    git.merge(&["30"], "2024-04-05");
    git.merge(&["50"], "2024-04-06");
    git.merge(&["60"], "2024-04-07");

    git.checkout_b("70");
    git.commit("071", "2024-05-01");

    git.checkout_b("80");
    git.commit("081", "2024-05-02");

    git.checkout("master");
    git.commit("004", "2024-05-03");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_004_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_004_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_004_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "branch_004");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_005() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");

    git.checkout("master");
    git.commit("002", "2024-01-02");

    git.checkout("10");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.commit("003", "2024-02-02");

    git.checkout_b("20");

    git.checkout("master");
    git.merge(&["10"], "2024-03-01");

    git.checkout("20");
    git.commit("021", "2024-03-02");

    git.checkout("master");
    git.merge(&["20"], "2024-03-03");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_005_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_005_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_005_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "branch_005");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_006() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");

    git.checkout("master");
    git.commit("002", "2024-01-02");

    git.checkout("10");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.commit("003", "2024-02-02");

    git.checkout_b("20");

    git.checkout("master");
    git.checkout_b("30");

    git.checkout("master");
    git.merge(&["10"], "2024-03-01");

    git.checkout("20");
    git.commit("021", "2024-03-02");

    git.checkout("master");
    git.merge(&["20"], "2024-03-03");

    git.checkout("30");
    git.commit("031", "2024-03-04");

    git.checkout("master");
    git.merge(&["30"], "2024-03-05");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_006_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_006_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_006_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "branch_006");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_007() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.merge(&["10"], "2024-02-02");

    git.checkout_b("20");
    git.commit("021", "2024-02-03");

    git.checkout("master");
    git.merge(&["20"], "2024-02-04");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_007_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_007_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_007_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "branch_007");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn branch_008() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");

    git.checkout("master");
    git.commit("002", "2024-01-02");

    git.checkout("10");
    git.commit("011", "2024-04-01");

    git.checkout("master");
    git.commit("003", "2024-02-01");

    git.checkout_b("20");

    git.checkout("master");
    git.merge(&["10"], "2024-03-01");

    git.checkout("20");
    git.commit("021", "2024-03-01");

    git.checkout("master");
    git.merge(&["20"], "2024-03-02");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_008_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_008_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_008_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "branch_008");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::abc("abc", &["a", "b", "c"])]
#[case::acb("acb", &["a", "c", "b"])]
#[case::bac("bac", &["b", "a", "c"])]
#[case::bca("bca", &["b", "c", "a"])]
#[case::cab("cab", &["c", "a", "b"])]
#[case::cba("cba", &["c", "b", "a"])]
#[case::unmerged_b("unmerged_b", &["a", "c"])]
fn branch_009(#[case] name: &str, #[case] merge_order: &[&str]) -> TestResult {
    // Interleaved feature work is merged in every order, or leaves one branch open.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);
    let mut date = date(2024, 1, 1);
    let mut next_date = || {
        let result = date.to_string();
        date = date.checked_add(1.day()).unwrap();
        result
    };

    git.init();
    git.commit("Initial commit", &next_date());

    for branch in ["a", "b", "c"] {
        git.checkout("master");
        git.checkout_b(branch);
        git.commit(&format!("Start {branch}"), &next_date());
    }

    git.checkout("master");
    git.commit("Update main", &next_date());

    for branch in ["b", "a", "c"] {
        git.checkout(branch);
        git.commit(&format!("Continue {branch}"), &next_date());
    }

    git.checkout("master");
    for branch in merge_order {
        git.merge(&[branch], &next_date());
    }

    git.log();

    let name = format!("branch_009_{name}");
    let options = &[
        GenerateGraphOption::new(
            format!("{name}_chrono"),
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            format!("{name}_topo"),
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, &name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::open("open", false)]
#[case::merged("merged", true)]
fn branch_010(#[case] name: &str, #[case] merge_d: bool) -> TestResult {
    // Only two branches overlap at a time. Branches a and d can share a column, as can b and c.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.merge(&["b"], "2024-01-04");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-05");

    git.checkout("master");
    git.merge(&["a"], "2024-01-06");
    git.checkout_b("d");
    git.commit("Start d", "2024-01-07");

    git.checkout("master");
    git.merge(&["c"], "2024-01-08");
    if merge_d {
        git.merge(&["d"], "2024-01-09");
    }

    git.log();

    let name = format!("branch_010_{name}");
    let mut options = vec![
        GenerateGraphOption::new(
            format!("{name}_chrono"),
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            format!("{name}_topo"),
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];
    if merge_d {
        // The merge of a is visible but its second parent is outside the loaded history.
        options.push(
            GenerateGraphOption::new(
                format!("{name}_chrono_max_count_7"),
                git::SortCommit::Chronological,
                graph::GraphStyle::Rounded,
            )
            .with_max_count(7),
        );
    }

    copy_git_dir(repo_path, &name);

    assert_graph_snapshots(repo_path, &options);

    Ok(())
}

#[test]
fn branch_011() -> TestResult {
    // Pairs of branches replace each other after an intervening commit on master.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);
    let mut date = date(2024, 1, 1);
    let mut next_date = || {
        let result = date.to_string();
        date = date.checked_add(1.day()).unwrap();
        result
    };

    git.init();
    git.commit("Initial commit", &next_date());

    for branch in ["a", "b", "c", "d"] {
        git.checkout("master");
        git.checkout_b(branch);
        git.commit(&format!("Start {branch}"), &next_date());
    }

    for (merged, started) in [(["c", "d"], ["e", "f"]), (["a", "b"], ["g", "h"])] {
        git.checkout("master");
        for branch in merged {
            git.merge(&[branch], &next_date());
        }
        git.commit("Update main", &next_date());

        for branch in started {
            git.checkout("master");
            git.checkout_b(branch);
            git.commit(&format!("Start {branch}"), &next_date());
        }
    }

    git.checkout("master");
    for branch in ["e", "f", "g", "h"] {
        git.merge(&[branch], &next_date());
    }

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "branch_011_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "branch_011_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "branch_011");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_001() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.checkout_b("20");
    git.commit("021", "2024-02-02");

    git.checkout("master");
    git.checkout_b("30");
    git.commit("031", "2024-02-03");

    git.checkout("10");
    git.commit("012", "2024-02-04");

    git.checkout("20");
    git.merge(&["10"], "2024-03-01");

    git.checkout("30");
    git.merge(&["10"], "2024-03-02");

    git.checkout("20");
    git.commit("022", "2024-03-03");

    git.checkout_b("40");
    git.commit("041", "2024-03-04");

    git.checkout("10");
    git.merge(&["20"], "2024-03-05");

    git.checkout("30");
    git.commit("032", "2024-03-06");

    git.checkout("10");
    git.merge(&["30"], "2024-03-07");

    git.checkout("40");
    git.merge(&["10"], "2024-03-08");

    git.checkout("master");
    git.merge(&["10"], "2024-03-09");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_001_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_001_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_001_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_001");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_002() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.commit("011", "2024-02-01");
    git.commit("012", "2024-02-02");

    git.checkout("master");
    git.checkout_b("20");
    git.commit("021", "2024-02-03");
    git.commit("022", "2024-02-04");

    git.checkout("master");
    git.checkout_b("30");
    git.commit("031", "2024-02-05");
    git.commit("032", "2024-02-06");

    git.checkout_b("40");
    git.commit("041", "2024-02-07");

    git.checkout("20");
    git.merge(&["10", "30"], "2024-03-01");

    git.checkout("master");
    git.merge(&["40"], "2024-03-02");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_002_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_002_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_002_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_002");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_003() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10a");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.checkout_b("20");
    git.commit("021", "2024-02-02");

    git.checkout("master");
    git.checkout_b("30");
    git.commit("031", "2024-02-03");

    git.checkout("10a");
    git.checkout_b("10b");
    git.checkout("10a");
    git.commit("012", "2024-02-04");

    git.checkout("20");
    git.merge(&["10a"], "2024-03-01");

    git.checkout("30");
    git.merge(&["10b"], "2024-03-02");

    git.checkout("master");
    git.merge(&["10a"], "2024-04-01");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_003_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_003_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_003_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_003");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_004() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10a");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.checkout_b("20");
    git.commit("021", "2024-02-02");

    git.checkout("master");
    git.checkout_b("30");
    git.commit("031", "2024-02-03");

    git.checkout("master");
    git.checkout_b("40");
    git.commit("041", "2024-02-04");

    git.checkout("10a");
    git.checkout_b("10c");

    git.checkout("10a");
    git.commit("012", "2024-02-05");

    git.checkout_b("10b");
    git.checkout("10a");
    git.commit("013", "2024-02-06");

    git.checkout("20");
    git.merge(&["10a"], "2024-03-01");

    git.checkout("30");
    git.merge(&["10b"], "2024-03-02");

    git.checkout("40");
    git.merge(&["10c"], "2024-03-03");

    git.checkout("master");
    git.merge(&["10a"], "2024-04-01");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_004_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_004_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_004_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
        GenerateGraphOption::new(
            "merge_004_curved",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        ),
        GenerateGraphOption::new(
            "merge_004_rounded_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "merge_004_angular_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "merge_004_curved_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_antialias(),
    ];

    copy_git_dir(repo_path, "merge_004");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_005() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.checkout_b("20");
    git.commit("021", "2024-02-02");

    git.checkout("10");
    git.commit("012", "2024-02-03");

    git.checkout("master");
    git.merge(&["10"], "2024-03-01");

    git.checkout_b("30");
    git.commit("031", "2024-04-01");
    git.commit("032", "2024-04-02");

    git.checkout("master");
    git.commit("002", "2024-04-03");

    git.checkout_b("40");
    git.commit("041", "2024-05-01");

    git.checkout("master");
    git.merge(&["40"], "2024-05-02");

    git.checkout_b("50");
    git.checkout_b("60");

    git.checkout("50");
    git.commit("051", "2024-06-01");

    git.checkout("60");
    git.commit("061", "2024-06-02");

    git.checkout("master");
    git.merge(&["60"], "2024-06-03");

    git.checkout("master");
    git.merge(&["30"], "2024-06-04");

    git.checkout("master");
    git.merge(&["20"], "2024-06-05");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_005_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_005_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_005_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_005");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_006() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.checkout("master");
    git.checkout_b("20");
    git.commit("021", "2024-02-02");

    git.merge(&["10"], "2024-03-02");

    git.checkout("10");
    git.commit("012", "2024-03-01");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_006_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_006_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_006_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_006");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_007() -> TestResult {
    // A merge detour must avoid unrelated commits in chronological order.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("feature");
    git.commit("Start feature", "2024-01-04");

    git.checkout("master");
    git.commit("Update base", "2024-01-02");

    git.checkout_b("integration");
    git.commit("Start integration", "2024-01-03");

    git.checkout("master");
    git.checkout_b("topic");
    git.commit("Add topic change", "2024-01-05");

    git.checkout("feature");
    git.merge(&["master"], "2024-01-06");

    git.checkout("integration");
    git.merge(&["topic"], "2024-01-07");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_007_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_007_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_007_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_007");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_008() -> TestResult {
    // A merge detour uses a free column before an unrelated branch line.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("feature");
    git.commit("Start feature", "2024-01-05");

    git.checkout("master");
    git.checkout_b("support");
    git.commit("Add support change", "2024-01-04");

    git.checkout("master");
    git.commit("Update base", "2024-01-02");

    git.checkout_b("topic");
    git.commit("Start topic", "2024-01-03");
    git.commit("Continue topic", "2024-01-07");

    git.checkout_b("review");
    git.commit("Review topic", "2024-01-08");

    git.checkout("feature");
    git.merge(&["master"], "2024-01-06");
    git.commit("Continue feature", "2024-01-09");

    git.checkout("topic");
    git.merge(&["support"], "2024-01-10");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_008_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_008_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_008_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_008");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_009() -> TestResult {
    // The merge's second-parent edge detours around "Continue topic".
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("topic");
    git.commit("Start topic", "2024-01-02");

    git.checkout_b("followup");
    git.commit("Continue topic", "2024-01-03");

    git.checkout("master");
    git.commit("Update base", "2024-01-04");

    git.checkout_b("feature");
    git.merge(&["topic"], "2024-01-05");

    git.checkout("master");
    git.commit("Continue base", "2024-01-06");
    git.branch_d("topic");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_009_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_009_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_009_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "merge_009");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::with_second_parent("merge_010_with_second_parent", true)]
#[case::without_second_parent("merge_010_without_second_parent", false)]
fn merge_010(#[case] name: &'static str, #[case] with_second_parent: bool) -> TestResult {
    // The feature merge is visible as a separate connection to the integration
    // merge's detour, which leads to their shared second parent.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("topic");
    git.commit("Start topic", "2024-01-02");

    git.checkout_b("followup");
    git.commit("Continue topic", "2024-01-03");

    git.checkout("master");
    git.checkout_b("review");
    git.commit("Start review", "2024-01-06");

    git.checkout_b("integration");
    git.merge(&["topic"], "2024-01-07");

    git.checkout("review");
    git.commit("Continue review", "2024-01-09");

    git.checkout("master");
    git.commit("Update base", "2024-01-04");

    git.checkout_b("feature");
    if with_second_parent {
        git.merge(&["topic"], "2024-01-05");
    } else {
        git.commit("Update feature", "2024-01-05");
    }

    git.checkout("master");
    git.commit("Continue base", "2024-01-08");

    git.checkout("review");
    git.branch_d("topic");

    git.log();

    let options = &[GenerateGraphOption::new(
        name,
        git::SortCommit::Chronological,
        graph::GraphStyle::Rounded,
    )];

    copy_git_dir(repo_path, name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::open("open", false)]
#[case::merged("merged", true)]
fn merge_011(#[case] name: &str, #[case] merge_feature: bool) -> TestResult {
    // One feature repeatedly syncs main as other pull requests land, then merges back.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);
    let mut date = date(2024, 1, 1);
    let mut next_date = || {
        let result = date.to_string();
        date = date.checked_add(1.day()).unwrap();
        result
    };

    git.init();
    git.commit("Initial commit", &next_date());
    git.checkout_b("feature");
    git.commit("Start feature", &next_date());

    for round in 1..=3 {
        let topic = format!("topic-{round}");
        git.checkout("master");
        git.checkout_b(&topic);
        git.commit(&format!("Topic {round}"), &next_date());

        git.checkout("feature");
        git.commit(&format!("Feature work {round}"), &next_date());

        git.checkout("master");
        git.merge(&[&topic], &next_date());
        git.branch_d(&topic);

        git.checkout("feature");
        git.merge(&["master"], &next_date());
        git.commit(&format!("After sync {round}"), &next_date());
    }

    if merge_feature {
        git.checkout("master");
        git.merge(&["feature"], &next_date());
    }

    git.log();

    let name = format!("merge_011_{name}");
    let options = &[
        GenerateGraphOption::new(
            format!("{name}_chrono"),
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            format!("{name}_topo"),
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            format!("{name}_primary_chrono"),
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_primary_branch("master"),
        GenerateGraphOption::new(
            format!("{name}_primary_topo"),
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        )
        .with_primary_branch("master"),
    ];

    copy_git_dir(repo_path, &name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::open("open", false)]
#[case::merged("merged", true)]
fn merge_012(#[case] name: &str, #[case] merge_followup: bool) -> TestResult {
    // Branch d starts at the tip of b, so b's merge detour can displace c and then a.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-04");

    git.checkout("master");
    git.merge(&["a"], "2024-01-05");

    git.checkout("b");
    git.commit("Continue b", "2024-01-06");
    git.checkout_b("d");
    git.commit("Follow up on b", "2024-01-07");

    git.checkout("master");
    git.merge(&["c"], "2024-01-08");
    git.merge(&["b"], "2024-01-09");
    if merge_followup {
        git.merge(&["d"], "2024-01-10");
    }

    git.log();

    let name = format!("merge_012_{name}");
    let options = &[
        GenerateGraphOption::new(
            format!("{name}_chrono"),
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            format!("{name}_topo"),
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, &name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_013() -> TestResult {
    // Reserving the merge line for a forces b's detour into an extra column.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.merge(&["a"], "2024-01-04");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-05");

    git.checkout("b");
    git.checkout_b("d");
    git.commit("Follow up on b", "2024-01-06");

    git.checkout("master");
    git.merge(&["b"], "2024-01-07");
    git.checkout_b("e");
    git.commit("Start e", "2024-01-08");

    git.checkout("master");
    git.merge(&["c"], "2024-01-09");
    git.merge(&["e"], "2024-01-10");
    git.merge(&["d"], "2024-01-11");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_013_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_013_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "merge_013");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn merge_014() -> TestResult {
    // The merges of the same master commit into a and b can share a detour.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.commit("Update main 1", "2024-01-04");
    git.checkout("b");
    git.merge(&["master"], "2024-01-05");
    git.commit("Continue b", "2024-01-06");

    git.checkout("master");
    git.commit("Update main 2", "2024-01-07");
    git.checkout("b");
    git.merge(&["master"], "2024-01-08");
    git.checkout("a");
    git.merge(&["master"], "2024-01-09");

    git.checkout("master");
    git.commit("Update main 3", "2024-01-10");
    git.merge(&["b"], "2024-01-11");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-12");

    git.checkout("master");
    git.commit("Update main 4", "2024-01-13");
    git.checkout("c");
    git.merge(&["master"], "2024-01-14");

    git.checkout("master");
    git.merge(&["a"], "2024-01-15");
    git.merge(&["c"], "2024-01-16");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "merge_014_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "merge_014_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "merge_014");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::direct("direct", false)]
#[case::detour("detour", true)]
fn merge_015(#[case] name: &str, #[case] extra_branches: bool) -> TestResult {
    // Branches a and c sync the same commit. Only c needs a detour unless d and e intervene.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");
    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");
    git.checkout("master");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-04");

    git.checkout("master");
    git.merge(&["b"], "2024-01-05");
    git.checkout("c");
    git.merge(&["master"], "2024-01-06");

    if extra_branches {
        git.checkout("master");
        git.checkout_b("d");
        git.commit("Start d", "2024-01-07");
    }

    git.checkout("a");
    git.merge(&["master"], "2024-01-08");

    git.checkout("master");
    if extra_branches {
        git.checkout_b("e");
        git.commit("Start e", "2024-01-09");
        git.checkout("master");
        git.merge(&["e"], "2024-01-10");
    }
    git.merge(&["a"], "2024-01-11");
    if extra_branches {
        git.merge(&["d"], "2024-01-12");
    }
    git.merge(&["c"], "2024-01-13");

    git.log();

    let name = format!("merge_015_{name}_topo");
    let options = &[GenerateGraphOption::new(
        &name,
        git::SortCommit::Topological,
        graph::GraphStyle::Rounded,
    )];

    copy_git_dir(repo_path, &name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::short("short", false)]
#[case::wide("wide", true)]
fn merge_016(#[case] name: &str, #[case] extra_branches: bool) -> TestResult {
    // The sync into c can use b's column even with other merges between b and a.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");
    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");
    git.checkout("master");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-04");

    if extra_branches {
        for (branch, date) in [
            ("g", "2024-01-05"),
            ("h", "2024-01-06"),
            ("i", "2024-01-07"),
        ] {
            git.checkout("master");
            git.checkout_b(branch);
            git.commit(&format!("Start {branch}"), date);
        }
    }

    git.checkout("master");
    git.merge(&["b"], "2024-01-08");
    git.checkout("c");
    git.merge(&["master"], "2024-01-09");

    git.checkout("master");
    if extra_branches {
        git.merge(&["g"], "2024-01-10");
        git.merge(&["h"], "2024-01-11");
        git.merge(&["i"], "2024-01-12");
    }
    git.merge(&["a"], "2024-01-13");
    git.checkout_b("d");
    git.commit("Start d", "2024-01-14");

    git.checkout("master");
    git.merge(&["c"], "2024-01-15");
    git.checkout_b("e");
    git.commit("Start e", "2024-01-16");
    git.checkout("master");
    git.checkout_b("f");
    git.commit("Start f", "2024-01-17");

    git.checkout("master");
    git.merge(&["d"], "2024-01-18");
    git.merge(&["e"], "2024-01-19");
    git.merge(&["f"], "2024-01-20");

    git.log();

    let name = format!("merge_016_{name}_topo");
    let options = &[GenerateGraphOption::new(
        &name,
        git::SortCommit::Topological,
        graph::GraphStyle::Rounded,
    )];

    copy_git_dir(repo_path, &name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn stash_001() -> TestResult {
    // Test case for multiple stashes, the most recent commit is normal commit
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.stash("2024-01-03");

    git.commit("003", "2024-01-04");

    git.stash("2024-01-05");

    git.commit("004", "2024-01-06");

    git.checkout_b("10");
    git.checkout("master");

    git.commit("005", "2024-01-07");
    git.commit("006", "2024-01-08");

    git.checkout("10");
    git.stash("2024-01-09");

    git.checkout("master");
    git.commit("007", "2024-01-10");

    let options = &[
        GenerateGraphOption::new(
            "stash_001_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_001_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_001_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "stash_001");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn stash_002() -> TestResult {
    // Test case for multiple stashes, the most recent commit is stash
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.stash("2024-01-03");

    git.commit("003", "2024-01-04");

    git.stash("2024-01-05");

    git.commit("004", "2024-01-06");

    git.checkout_b("10");
    git.checkout("master");

    git.commit("005", "2024-01-07");
    git.commit("006", "2024-01-08");

    git.checkout("10");
    git.stash("2024-01-09");

    let options = &[
        GenerateGraphOption::new(
            "stash_002_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_002_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_002_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "stash_002");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn stash_003() -> TestResult {
    // Test case for unreachable stash
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout_b("10");
    git.commit("011", "2024-02-01");

    git.stash("2024-02-02");

    git.checkout("master");
    git.commit("003", "2024-03-01");

    git.branch_d("10");

    let options = &[
        GenerateGraphOption::new(
            "stash_003_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_003_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_003_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "stash_003");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn stash_004() -> TestResult {
    // Test case for multiple stashes for the same commit
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.stash("2024-02-01");
    git.stash("2024-02-02");
    git.stash("2024-02-03");

    git.commit("003", "2024-03-01");

    let options = &[
        GenerateGraphOption::new(
            "stash_004_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_004_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "stash_004_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "stash_004");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn orphan_001() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout_orphan("o1");
    git.commit("011", "2024-01-03");

    git.checkout("master");
    git.commit("003", "2024-01-04");

    git.checkout("o1");
    git.commit("012", "2024-01-05");

    git.checkout("master");
    git.commit("004", "2024-01-06");

    git.checkout_orphan("o2");
    git.commit("021", "2024-01-07");
    git.commit("022", "2024-01-08");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "orphan_001_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "orphan_001_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "orphan_001_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "orphan_001");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn orphan_002() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout_b("010");
    git.commit("011", "2024-01-03");

    git.checkout("master");
    git.merge(&["010"], "2024-01-04");

    git.commit("003", "2024-02-01");

    git.checkout_orphan("o1");
    git.commit("021", "2024-02-02");
    git.commit("022", "2024-02-03");

    git.checkout("master");
    git.commit("004", "2024-02-04");
    git.commit("005", "2024-02-05");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "orphan_002_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "orphan_002_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "orphan_002_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "orphan_002");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn orphan_003() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Root 1", "2024-01-01");
    git.checkout_orphan("o1");
    git.commit("Root 2", "2024-01-02");
    git.checkout_orphan("o2");
    git.commit("Root 3", "2024-01-03");

    // Every row has the same empty edge list, but its commit is in a different column.
    let repository = git::Repository::load(
        repo_path,
        &git::LogOptions::default(),
        &git::RevListOptions::all(),
    )?;
    let graph = graph::calc_graph(&repository, None);
    assert!(graph.edges.iter().all(Vec::is_empty));
    assert_eq!(
        graph
            .commits
            .iter()
            .map(|commit| graph.commit_pos_map[&commit.commit_hash].0)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );

    let options = &[GenerateGraphOption::new(
        "orphan_003",
        git::SortCommit::Chronological,
        graph::GraphStyle::Rounded,
    )];
    copy_git_dir(repo_path, "orphan_003");
    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn head_001() -> TestResult {
    // Test case for detached HEAD
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout_b("10");
    git.commit("011", "2024-01-03");
    git.commit("012", "2024-01-04");

    let hash = git.rev_parse_head();

    git.checkout("master");
    git.commit("003", "2024-01-05");
    git.commit("004", "2024-01-06");

    git.checkout(hash.as_str());
    git.branch_d("10");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "head_001_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "head_001_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "head_001_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
    ];

    copy_git_dir(repo_path, "head_001");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_001() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");

    git.checkout_b("10");
    git.checkout_b("20");

    git.checkout("master");
    git.commit("002", "2024-01-02");

    git.checkout("20");
    git.commit("021", "2024-02-01");

    git.checkout("10");
    git.commit("011", "2024-02-02");
    git.commit("012", "2024-02-03");

    git.checkout("master");
    git.checkout_b("30");
    git.commit("031", "2024-02-04");

    git.checkout("10");
    git.commit("013", "2024-03-01");

    git.checkout_b("40");

    git.checkout("20");
    git.merge(&["10"], "2024-03-02");
    git.commit("022", "2024-03-03");

    git.checkout("master");
    git.merge(&["30"], "2024-03-03");
    git.commit("003", "2024-03-04");

    git.checkout("40");
    git.merge(&["master"], "2024-04-01");
    git.commit("041", "2024-04-02");

    git.checkout("master");
    git.merge(&["40"], "2024-04-03");

    git.checkout("20");
    git.checkout_b("50");

    git.checkout("20");
    git.commit("023", "2024-05-01");
    git.commit("024", "2024-05-02");

    git.checkout("50");
    git.merge(&["20"], "2024-05-03");
    git.commit("051", "2024-05-04");

    git.checkout("20");
    git.merge(&["50"], "2024-05-05");

    git.checkout("30");
    git.commit("032", "2024-06-01");

    git.checkout("20");
    git.commit("025", "2024-06-02");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_001_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_001_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_001_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
        GenerateGraphOption::new(
            "complex_001_curved",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        ),
        GenerateGraphOption::new(
            "complex_001_rounded_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "complex_001_angular_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "complex_001_curved_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_antialias(),
    ];

    copy_git_dir(repo_path, "complex_001");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_002() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);
    git.init();

    let mut date = date(2024, 1, 1);
    let mut next_date = || {
        let result = date.to_string();
        date = date.checked_add(1.day()).unwrap();
        result
    };
    git.commit("Root", &next_date());
    for lane in 0..6 {
        git.checkout("master");
        git.checkout_b(&format!("lane-{lane}"));
        git.commit(&format!("Lane {lane}"), &next_date());
    }

    // Repeated forks at different columns, with cross-lane merges to create
    // both left/right connections of different lengths.
    for round in 0..2 {
        for lane in 0..6 {
            let branch = format!("lane-{lane}");
            let spur = format!("spur-{round}-{lane}");
            git.checkout(&branch);
            git.checkout_b(&spur);
            git.commit(&format!("Fork {round}-{lane}"), &next_date());
            git.checkout(&branch);
            git.commit(&format!("Advance {round}-{lane}"), &next_date());
            git.merge(&[&spur], &next_date());
            git.merge(&[&format!("lane-{}", (lane + 2) % 6)], &next_date());
        }
    }

    let repository = git::Repository::load(
        repo_path,
        &git::LogOptions::default(),
        &git::RevListOptions::all(),
    )?;
    let graph = graph::calc_graph(&repository, None);
    let mut connections: FxHashMap<(graph::EdgeType, usize), FxHashSet<(usize, usize)>> =
        FxHashMap::default();
    for edges in &graph.edges {
        for corner in edges {
            let side_type = match corner.edge_type {
                graph::EdgeType::RightTop | graph::EdgeType::RightBottom => graph::EdgeType::Right,
                graph::EdgeType::LeftTop | graph::EdgeType::LeftBottom => graph::EdgeType::Left,
                _ => continue,
            };
            let side = edges
                .iter()
                .find(|e| {
                    e.edge_type == side_type
                        && e.associated_line_pos_x == corner.associated_line_pos_x
                })
                .unwrap();
            connections
                .entry((corner.edge_type, side.pos_x.abs_diff(corner.pos_x)))
                .or_default()
                .insert((side.pos_x.min(corner.pos_x), corner.associated_line_pos_x));
        }
    }
    for corner_type in [
        graph::EdgeType::RightTop,
        graph::EdgeType::RightBottom,
        graph::EdgeType::LeftTop,
    ] {
        assert!(
            connections.iter().any(|(&(t, _), placements)| {
                t == corner_type
                    && placements.iter().map(|p| p.0).collect::<FxHashSet<_>>().len() > 1
                    && placements.iter().map(|p| p.1).collect::<FxHashSet<_>>().len() > 1
            }),
            "missing repeated {corner_type:?} connections at different columns/colors: {connections:?}"
        );
    }
    assert!(connections.keys().any(|&(_, distance)| distance >= 4));

    let options = &[
        GenerateGraphOption::new(
            "complex_002_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
        GenerateGraphOption::new(
            "complex_002_curved",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        ),
        GenerateGraphOption::new(
            "complex_002_angular_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "complex_002_curved_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "complex_002_angular_single",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_cell_width_type(graph::CellWidthType::Single),
        GenerateGraphOption::new(
            "complex_002_curved_single",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_cell_width_type(graph::CellWidthType::Single),
        GenerateGraphOption::new(
            "complex_002_angular_single_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_cell_width_type(graph::CellWidthType::Single)
        .with_antialias(),
        GenerateGraphOption::new(
            "complex_002_curved_single_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_cell_width_type(graph::CellWidthType::Single)
        .with_antialias(),
    ];
    copy_git_dir(repo_path, "complex_002");
    assert_graph_snapshots(repo_path, options);
    Ok(())
}

#[test]
fn complex_003() -> TestResult {
    // Multiple sync merges have free columns inside a long-lived support branch.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);
    let date = |day| format!("2024-01-{day:02}");

    git.init();

    git.commit("Initial commit", &date(1));

    for feature in 1..=4 {
        git.checkout("master");
        git.checkout_b(&format!("feature-{feature}"));
        git.commit(&format!("Start feature {feature}"), &date(12 - feature));
    }

    git.checkout("master");
    git.checkout_b("support");
    git.commit("Add support change", &date(7));

    git.checkout("master");
    for base in 1..=4 {
        git.commit(&format!("Update base {base}"), &date(base + 1));
        git.checkout_b(&format!("base-{base}"));
        git.checkout("master");
    }

    git.checkout_b("topic");
    git.commit("Start topic", &date(6));
    git.commit("Continue topic", &date(16));

    for review in 1..=4 {
        git.checkout("topic");
        git.checkout_b(&format!("review-{review}"));
        git.commit(&format!("Review topic {review}"), &date(21 - review));
    }

    for feature in 1..=4 {
        git.checkout(&format!("feature-{feature}"));
        git.merge(&[&format!("base-{}", 5 - feature)], &date(16 - feature));
        git.commit(&format!("Continue feature {feature}"), &date(25 - feature));
    }

    git.checkout("topic");
    git.merge(&["support"], &date(25));

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_003_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_003_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_003_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        ),
        GenerateGraphOption::new(
            "complex_003_curved",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        ),
        GenerateGraphOption::new(
            "complex_003_rounded_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "complex_003_angular_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_antialias(),
        GenerateGraphOption::new(
            "complex_003_curved_antialias",
            git::SortCommit::Chronological,
            graph::GraphStyle::Curved,
        )
        .with_antialias(),
    ];

    copy_git_dir(repo_path, "complex_003");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_004() -> TestResult {
    // Short-lived pull requests reuse columns between two ongoing feature branches.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);
    let mut date = date(2024, 1, 1);
    let mut next_date = || {
        let result = date.to_string();
        date = date.checked_add(1.day()).unwrap();
        result
    };

    git.init();
    git.commit("Initial commit", &next_date());

    for branch in ["feature-a", "feature-b"] {
        git.checkout("master");
        git.checkout_b(branch);
        git.commit(&format!("Start {branch}"), &next_date());
    }

    git.checkout("master");
    git.commit("Update main", &next_date());

    for round in 1..=3 {
        let topic = format!("topic-{round}");
        git.checkout("master");
        git.checkout_b(&topic);
        git.commit(&format!("Start topic {round}"), &next_date());

        git.checkout("feature-a");
        git.commit(&format!("Feature a work {round}"), &next_date());

        git.checkout(&topic);
        git.commit(&format!("Finish topic {round}"), &next_date());
        git.checkout("master");
        git.merge(&[&topic], &next_date());
        git.branch_d(&topic);

        // Feature b pauses for a round, then resumes after more work has landed.
        if round != 2 {
            git.checkout("feature-b");
            git.commit(&format!("Feature b work {round}"), &next_date());
        }
    }

    git.log();

    let mut options = Vec::new();
    for (name, sort) in [
        ("chrono", git::SortCommit::Chronological),
        ("topo", git::SortCommit::Topological),
    ] {
        options.push(GenerateGraphOption::new(
            format!("complex_004_{name}"),
            sort,
            graph::GraphStyle::Rounded,
        ));
        options.push(
            GenerateGraphOption::new(
                format!("complex_004_primary_{name}"),
                sort,
                graph::GraphStyle::Rounded,
            )
            .with_primary_branch("master"),
        );

        // Cut through merge parents and the ongoing feature lines at different rows.
        for max_count in [2, 3, 6] {
            options.push(
                GenerateGraphOption::new(
                    format!("complex_004_{name}_max_count_{max_count}"),
                    sort,
                    graph::GraphStyle::Rounded,
                )
                .with_max_count(max_count),
            );
        }
    }

    copy_git_dir(repo_path, "complex_004");

    assert_graph_snapshots(repo_path, &options);

    Ok(())
}

#[test]
fn complex_005() -> TestResult {
    // The shortest detours for c include the columns needed by a and b.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);
    let mut date = date(2024, 1, 1);
    let mut next_date = || {
        let result = date.to_string();
        date = date.checked_add(1.day()).unwrap();
        result
    };

    git.init();
    git.commit("Initial commit", &next_date());

    for branch in ["a", "b", "c"] {
        git.checkout("master");
        git.checkout_b(branch);
        git.commit(&format!("Start {branch}"), &next_date());
    }

    git.checkout("master");
    git.merge(&["b"], &next_date());

    git.checkout("c");
    git.checkout_b("d");
    git.commit("Follow up on c", &next_date());

    git.checkout("master");
    git.merge(&["c"], &next_date());
    git.checkout_b("e");
    git.commit("Start e", &next_date());

    git.checkout("master");
    git.merge(&["a"], &next_date());

    for branch in ["d", "e"] {
        git.checkout(branch);
        git.commit(&format!("Continue {branch}"), &next_date());
    }

    for branch in ["f", "g"] {
        git.checkout("master");
        git.checkout_b(branch);
        git.commit(&format!("Start {branch}"), &next_date());
    }

    git.checkout("master");
    for branch in ["f", "g", "e", "d"] {
        git.merge(&[branch], &next_date());
    }

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_005_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_005_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "complex_005");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_006() -> TestResult {
    // Reusing f's column for a can force the merge of c to detour around d in a new column.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.merge(&["b"], "2024-01-04");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-05");
    git.checkout_b("d");
    git.commit("Follow up on c", "2024-01-06");

    git.checkout("master");
    git.merge(&["a"], "2024-01-07");
    git.checkout_b("e");
    git.commit("Start e", "2024-01-08");

    git.checkout("master");
    git.merge(&["c"], "2024-01-09");
    git.checkout_b("f");
    git.commit("Start f", "2024-01-10");

    git.checkout("master");
    git.merge(&["d"], "2024-01-11");
    git.merge(&["f"], "2024-01-12");
    git.merge(&["e"], "2024-01-13");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_006_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_006_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "complex_006");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::standalone("complex_007", false)]
#[case::wider_history("complex_007_wider", true)]
fn complex_007(#[case] name: &str, #[case] extra_branches: bool) -> TestResult {
    // Staggered syncs of master into a and d leave two disjoint detours.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("b");
    git.commit("Start b", "2024-01-02");
    git.checkout("master");
    git.checkout_b("a");
    git.commit("Start a", "2024-01-03");

    git.checkout("master");
    git.merge(&["b"], "2024-01-04");
    git.checkout("a");
    git.merge(&["master"], "2024-01-05");

    git.checkout("master");
    git.commit("Update main", "2024-01-06");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-07");
    git.checkout("master");
    git.checkout_b("d");
    git.commit("Start d", "2024-01-08");

    git.checkout("master");
    git.merge(&["c"], "2024-01-09");
    git.checkout("d");
    git.merge(&["master"], "2024-01-10");

    git.checkout("master");
    git.merge(&["a"], "2024-01-11");
    git.checkout_b("e");
    git.commit("Start e", "2024-01-12");
    git.checkout("d");
    git.merge(&["master"], "2024-01-13");

    git.checkout("master");
    git.merge(&["e"], "2024-01-14");
    git.merge(&["d"], "2024-01-15");

    if extra_branches {
        // A wider group of unrelated branches should leave the earlier detours unchanged.
        git.commit("Update main", "2024-01-16");
        let mut date = date(2024, 1, 17);
        let mut next_date = || {
            let result = date.to_string();
            date = date.checked_add(1.day()).unwrap();
            result
        };
        let branches = ["f", "g", "h", "i", "j"];
        for branch in branches {
            git.checkout("master");
            git.checkout_b(branch);
            git.commit(&format!("Start {branch}"), &next_date());
        }
        git.checkout("master");
        for branch in branches {
            git.merge(&[branch], &next_date());
        }
    }

    git.log();

    let options = &[
        GenerateGraphOption::new(
            format!("{name}_chrono"),
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            format!("{name}_topo"),
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_008() -> TestResult {
    // Routing the oldest merge first would force c's detour into an extra column.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");
    git.checkout_b("b");
    git.commit("Follow up on a", "2024-01-03");

    git.checkout("master");
    git.merge(&["a"], "2024-01-04");
    git.checkout("b");
    git.checkout_b("c");
    git.commit("Follow up on b", "2024-01-05");

    git.checkout("master");
    git.merge(&["b"], "2024-01-06");
    git.checkout_b("d");
    git.commit("Start d", "2024-01-07");

    git.checkout("c");
    git.checkout_b("e");
    git.commit("Follow up on c", "2024-01-08");

    git.checkout("master");
    git.merge(&["c"], "2024-01-09");
    git.merge(&["d"], "2024-01-10");
    git.merge(&["e"], "2024-01-11");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_008_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_008_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "complex_008");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[rstest]
#[case::open("open", false)]
#[case::merged("merged", true)]
fn complex_009(#[case] name: &str, #[case] merge_e: bool) -> TestResult {
    // Branches a and d can share a column, leaving e's column free for b's detour.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.merge(&["a"], "2024-01-04");
    git.commit("Update main", "2024-01-05");

    git.checkout("b");
    git.checkout_b("c");
    git.commit("Follow up on b", "2024-01-06");

    git.checkout("master");
    git.checkout_b("d");
    git.commit("Start d", "2024-01-07");

    git.checkout("master");
    git.merge(&["b"], "2024-01-08");

    git.checkout_b("e");
    git.commit("Start e", "2024-01-09");

    git.checkout("master");
    git.merge(&["c"], "2024-01-10");
    git.merge(&["d"], "2024-01-11");
    if merge_e {
        git.merge(&["e"], "2024-01-12");
    }

    git.log();

    let name = format!("complex_009_{name}");
    let options = &[
        GenerateGraphOption::new(
            format!("{name}_chrono"),
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            format!("{name}_topo"),
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, &name);

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_010() -> TestResult {
    // Always choosing the last column to become vacant would widen a's detour.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("a");
    git.checkout_b("c");
    git.commit("Follow up on a", "2024-01-04");

    git.checkout("master");
    git.merge(&["b"], "2024-01-05");

    git.checkout("c");
    git.commit("Continue c", "2024-01-06");

    git.checkout("master");
    git.merge(&["a"], "2024-01-07");

    git.checkout("c");
    git.checkout_b("d");
    git.commit("Follow up on c", "2024-01-08");

    git.checkout("master");
    git.checkout_b("e");
    git.commit("Start e", "2024-01-09");

    git.checkout("master");
    git.merge(&["c"], "2024-01-10");

    git.checkout_b("f");
    git.commit("Start f", "2024-01-11");

    git.checkout("master");
    git.merge(&["f"], "2024-01-12");
    git.merge(&["d"], "2024-01-13");
    git.merge(&["e"], "2024-01-14");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_010_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_010_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "complex_010");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_011() -> TestResult {
    // Routing the longest detour first leaves a shared column for b and e.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.checkout_b("c");
    git.commit("Start c", "2024-01-04");

    git.checkout("master");
    git.commit("Update main 1", "2024-01-05");

    git.checkout("b");
    git.merge(&["master"], "2024-01-06");

    git.checkout("master");
    git.checkout_b("d");
    git.commit("Start d", "2024-01-07");

    git.checkout("master");
    git.merge(&["d"], "2024-01-08");

    git.checkout("a");
    git.merge(&["master"], "2024-01-09");

    git.checkout("master");
    git.merge(&["c"], "2024-01-10");
    git.merge(&["b"], "2024-01-11");

    git.checkout_b("e");
    git.commit("Start e", "2024-01-12");

    git.checkout("a");
    git.merge(&["master"], "2024-01-13");

    git.checkout("master");
    git.commit("Update main 2", "2024-01-14");

    git.checkout("a");
    git.merge(&["master"], "2024-01-15");

    git.checkout("master");
    git.commit("Update main 3", "2024-01-16");

    git.checkout("e");
    git.merge(&["master"], "2024-01-17");

    git.checkout("master");
    git.merge(&["a"], "2024-01-18");

    git.checkout_b("f");
    git.commit("Start f", "2024-01-19");

    git.checkout("master");
    git.checkout_b("g");
    git.commit("Start g", "2024-01-20");

    git.checkout("master");
    git.merge(&["e"], "2024-01-21");
    git.merge(&["g"], "2024-01-22");
    git.merge(&["f"], "2024-01-23");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_011_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_011_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "complex_011");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn complex_012() -> TestResult {
    // Five syncs need an extra column in both forward and reverse parent order.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("a");
    git.commit("Start a", "2024-01-02");

    git.checkout("master");
    git.checkout_b("b");
    git.commit("Start b", "2024-01-03");

    git.checkout("master");
    git.merge(&["a"], "2024-01-04");

    git.checkout_b("c");
    git.commit("Start c", "2024-01-05");

    git.checkout("master");
    git.checkout_b("d");
    git.commit("Start d", "2024-01-06");

    git.checkout("b");
    git.merge(&["master"], "2024-01-07");

    git.checkout("master");
    git.checkout_b("e");
    git.commit("Start e", "2024-01-08");

    git.checkout("master");
    git.merge(&["d"], "2024-01-09");

    git.checkout("c");
    git.merge(&["master"], "2024-01-10");

    git.checkout("master");
    git.merge(&["e"], "2024-01-11");

    git.checkout_b("f");
    git.commit("Start f", "2024-01-12");

    git.checkout("b");
    git.merge(&["master"], "2024-01-13");

    git.checkout("master");
    git.merge(&["c"], "2024-01-14");

    git.checkout_b("g");
    git.commit("Start g", "2024-01-15");

    git.checkout("master");
    git.merge(&["f"], "2024-01-16");

    git.checkout("g");
    git.merge(&["master"], "2024-01-17");

    git.checkout("master");
    git.checkout_b("h");
    git.commit("Start h", "2024-01-18");

    git.checkout("master");
    git.merge(&["b"], "2024-01-19");

    git.checkout("h");
    git.merge(&["master"], "2024-01-20");

    git.checkout("master");
    git.checkout_b("i");
    git.commit("Start i", "2024-01-21");

    git.checkout("master");
    git.checkout_b("j");
    git.commit("Start j", "2024-01-22");

    git.checkout("master");
    git.merge(&["j"], "2024-01-23");
    git.merge(&["i"], "2024-01-24");
    git.merge(&["h"], "2024-01-25");
    git.merge(&["g"], "2024-01-26");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "complex_012_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        ),
        GenerateGraphOption::new(
            "complex_012_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        ),
    ];

    copy_git_dir(repo_path, "complex_012");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn primary_branch_001() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout_b("feature1");
    git.commit("feat1", "2024-01-03");

    git.checkout("master");
    git.commit("003", "2024-01-04");

    git.checkout_b("feature2");
    git.commit("feat2", "2024-01-05");

    git.checkout("master");
    git.merge(&["feature1"], "2024-01-06");

    git.checkout("feature2");
    git.commit("feat2-2", "2024-01-07");

    git.checkout("master");
    git.checkout_b("feature3");
    git.commit("feat3", "2024-01-08");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "primary_branch_001_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_primary_branch("master"),
        GenerateGraphOption::new(
            "primary_branch_001_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        )
        .with_primary_branch("master"),
    ];

    copy_git_dir(repo_path, "primary_branch_001");

    assert_graph_snapshots(repo_path, options);

    let normal_repository = git::Repository::load(
        repo_path,
        &git::LogOptions::default(),
        &git::RevListOptions::all(),
    )?;
    let normal_graph = graph::calc_graph(&normal_repository, None);
    let normal_feature_tip = normal_graph
        .commits
        .iter()
        .find(|c| c.subject == "feat3")
        .unwrap();
    assert_eq!(
        normal_graph.commit_pos_map[&normal_feature_tip.commit_hash].0,
        0
    );

    for sort in [git::SortCommit::Chronological, git::SortCommit::Topological] {
        let log_options = git::LogOptions {
            sort,
            ..Default::default()
        };
        let repository =
            git::Repository::load(repo_path, &log_options, &git::RevListOptions::all())?;
        let graph = graph::calc_graph(&repository, Some("master"));

        assert_eq!(graph.warning, None);

        for subject in ["001", "002", "003"] {
            let commit = graph.commits.iter().find(|c| c.subject == subject).unwrap();
            assert_eq!(
                graph.commit_pos_map[&commit.commit_hash].0, 0,
                "primary branch commit {subject} was not pinned to column 0"
            );
        }

        let merge_commit = graph
            .commits
            .iter()
            .find(|c| c.parent_commit_hashes.len() == 2)
            .unwrap();
        assert_eq!(
            graph.commit_pos_map[&merge_commit.commit_hash].0, 0,
            "primary branch merge commit was not pinned to column 0"
        );

        for subject in ["feat1", "feat2", "feat2-2", "feat3"] {
            let commit = graph.commits.iter().find(|c| c.subject == subject).unwrap();
            assert!(
                graph.commit_pos_map[&commit.commit_hash].0 >= 1,
                "feature commit {subject} was assigned to column 0"
            );
        }
    }

    Ok(())
}

#[test]
fn primary_branch_002() -> TestResult {
    // A merge detour uses a free inner column beside the primary branch.
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();

    let git = &GitRepository::new(repo_path);

    git.init();

    git.commit("Initial commit", "2024-01-01");

    git.checkout_b("base");
    git.commit("Update base", "2024-01-02");

    git.checkout_b("topic");
    git.commit("Add topic change", "2024-01-03");

    git.checkout("master");
    git.checkout_b("work");
    git.commit("Start feature", "2024-01-04");
    git.merge(&["base"], "2024-01-05");

    git.checkout("master");
    git.commit("Update primary", "2024-01-06");

    git.checkout_b("join");
    git.merge(&["work", "topic"], "2024-01-07");

    git.log();

    let options = &[
        GenerateGraphOption::new(
            "primary_branch_002_chrono",
            git::SortCommit::Chronological,
            graph::GraphStyle::Rounded,
        )
        .with_primary_branch("master"),
        GenerateGraphOption::new(
            "primary_branch_002_topo",
            git::SortCommit::Topological,
            graph::GraphStyle::Rounded,
        )
        .with_primary_branch("master"),
        GenerateGraphOption::new(
            "primary_branch_002_angular",
            git::SortCommit::Chronological,
            graph::GraphStyle::Angular,
        )
        .with_primary_branch("master"),
    ];

    copy_git_dir(repo_path, "primary_branch_002");

    assert_graph_snapshots(repo_path, options);

    Ok(())
}

#[test]
fn primary_branch_merge_back() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout_b("feature");
    git.commit("feat1", "2024-01-03");
    git.commit("feat2", "2024-01-04");

    git.checkout("master");
    git.commit("003", "2024-01-05");
    git.merge(&["feature"], "2024-01-06");

    // Add another commit to master after merge
    git.commit("004", "2024-01-07");

    // Also a newer feature branch commit
    git.checkout("feature");
    git.commit("feat3", "2024-01-08");
    git.checkout("master");

    let repository = git::Repository::load(
        repo_path,
        &git::LogOptions::default(),
        &git::RevListOptions::all(),
    )?;
    let graph = graph::calc_graph(&repository, Some("master"));

    let m4 = graph.commits.iter().find(|c| c.subject == "004").unwrap();
    let merge_commit = graph
        .commits
        .iter()
        .find(|c| c.parent_commit_hashes.len() == 2)
        .unwrap();
    let m3 = graph.commits.iter().find(|c| c.subject == "003").unwrap();
    let m2 = graph.commits.iter().find(|c| c.subject == "002").unwrap();
    let m1 = graph.commits.iter().find(|c| c.subject == "001").unwrap();
    let feat3 = graph.commits.iter().find(|c| c.subject == "feat3").unwrap();
    let feat2 = graph.commits.iter().find(|c| c.subject == "feat2").unwrap();
    let feat1 = graph.commits.iter().find(|c| c.subject == "feat1").unwrap();

    // Primary branch spine commits must all be on column 0
    assert_eq!(graph.commit_pos_map[&m4.commit_hash].0, 0);
    assert_eq!(graph.commit_pos_map[&merge_commit.commit_hash].0, 0);
    assert_eq!(graph.commit_pos_map[&m3.commit_hash].0, 0);
    assert_eq!(graph.commit_pos_map[&m2.commit_hash].0, 0);
    assert_eq!(graph.commit_pos_map[&m1.commit_hash].0, 0);

    // Feature branch commits must be placed in columns >= 1
    assert!(graph.commit_pos_map[&feat3.commit_hash].0 >= 1);
    assert!(graph.commit_pos_map[&feat2.commit_hash].0 >= 1);
    assert!(graph.commit_pos_map[&feat1.commit_hash].0 >= 1);

    Ok(())
}

#[test]
fn primary_branch_fallback_unresolved_or_none() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");
    git.checkout_b("feature");
    git.commit("feat1", "2024-01-04");
    git.checkout("master");
    git.commit("003", "2024-01-03");

    let repository = git::Repository::load(
        repo_path,
        &git::LogOptions::default(),
        &git::RevListOptions::all(),
    )?;

    let graph_none = graph::calc_graph(&repository, None);
    let graph_unknown = graph::calc_graph(&repository, Some("nonexistent_branch"));

    // Unknown branch must fall back gracefully to the normal layout
    assert_eq!(graph_none.commit_pos_map, graph_unknown.commit_pos_map);
    assert_eq!(graph_none.warning, None);
    assert_eq!(
        graph_unknown.warning.as_deref(),
        Some("Primary branch 'nonexistent_branch' could not be resolved")
    );

    Ok(())
}

#[test]
fn primary_branch_max_count() -> TestResult {
    let dir = tempfile::tempdir()?;
    let repo_path = dir.path();
    let git = &GitRepository::new(repo_path);

    git.init();
    git.commit("001", "2024-01-01");
    git.commit("002", "2024-01-02");

    git.checkout_b("feature");
    git.commit("feat1", "2024-01-03");
    git.commit("feat2", "2024-01-04");
    git.commit("feat3", "2024-01-05");

    git.checkout("master");

    let list_opts = git::RevListOptions::all();
    let log_opts = |c| git::LogOptions {
        max_count: Some(c),
        ..Default::default()
    };

    // Case 1: max_count = 2 (only feat3 and feat2 loaded, primary branch master tip is excluded)
    // Must return warning and fall back to the normal graph layout.
    let repo_truncated = git::Repository::load(repo_path, &log_opts(2), &list_opts)?;
    let graph_truncated = graph::calc_graph(&repo_truncated, Some("master"));
    let graph_normal = graph::calc_graph(&repo_truncated, None);
    assert_eq!(graph_truncated.commit_pos_map, graph_normal.commit_pos_map);
    assert_eq!(
        graph_truncated.warning.as_deref(),
        Some("Primary branch 'master' could not be resolved")
    );

    // Case 2: max_count = 5 (all commits loaded, primary branch master tip is visible)
    // Feature commits must be on pos_x = 1, and master commits on pos_x = 0.
    let repo_full = git::Repository::load(repo_path, &log_opts(5), &list_opts)?;
    let graph_full = graph::calc_graph(&repo_full, Some("master"));
    let feat3_full = graph_full
        .commits
        .iter()
        .find(|c| c.subject == "feat3")
        .unwrap();
    let m2_full = graph_full
        .commits
        .iter()
        .find(|c| c.subject == "002")
        .unwrap();
    assert_eq!(graph_full.commit_pos_map[&feat3_full.commit_hash].0, 1);
    assert_eq!(graph_full.commit_pos_map[&m2_full.commit_hash].0, 0);

    // Case 3: max_count = 4 (feat3, feat2, feat1, 002 loaded; master tip 002 is included, older 001 truncated)
    // Pinning the visible part of the spine to column 0.
    let repo_part = git::Repository::load(repo_path, &log_opts(4), &list_opts)?;
    let graph_part = graph::calc_graph(&repo_part, Some("master"));
    let feat3_part = graph_part
        .commits
        .iter()
        .find(|c| c.subject == "feat3")
        .unwrap();
    let m2_part = graph_part
        .commits
        .iter()
        .find(|c| c.subject == "002")
        .unwrap();
    assert_eq!(graph_part.commit_pos_map[&feat3_part.commit_hash].0, 1);
    assert_eq!(graph_part.commit_pos_map[&m2_part.commit_hash].0, 0);

    Ok(())
}
