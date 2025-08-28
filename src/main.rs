use clap::{ArgMatches, Command};
use inquire::{Editor, Select};
use std::process::{exit, ExitCode};

pub struct CosmicTypeDef {
    pub key: &'static str,
    pub mnemonic: &'static str,
    pub description: &'static str,
}

pub const COSMIC_TYPES: &[CosmicTypeDef] = &[
    CosmicTypeDef {
        key: "Star",
        mnemonic: "Shiny Technology Added or Refined",
        description: "New features or improvement",
    },
    CosmicTypeDef {
        key: "Comet",
        mnemonic: "Code or Module Error Terminated",
        description: "Close an issue or bug",
    },
    CosmicTypeDef {
        key: "Nebula",
        mnemonic: "New Efficient Better Understandable Logic Achieved",
        description: "Re factorisation",
    },
    CosmicTypeDef {
        key: "Pulsar",
        mnemonic: "Powerful Upgrade, Less Sluggish, Agile Response",
        description: "Performance of improvement",
    },
    CosmicTypeDef {
        key: "Quasar",
        mnemonic: "Quick Adjustments for Superior Accuracy and Readability",
        description: "Update documentation",
    },
    CosmicTypeDef {
        key: "Asteroid Belt",
        mnemonic: "Adjustments, Sweeps, Tidy-ups, Elimination, Reordering",
        description: "Maintenance",
    },
    CosmicTypeDef {
        key: "Solar Flare",
        mnemonic: "Securing Our Logic Against Regressions, Failures, Latencies",
        description: "Update tests",
    },
    CosmicTypeDef {
        key: "Dwarf Planet",
        mnemonic: "Details Warranted Attention… Tiny Enhanced",
        description: "Minor essential update",
    },
    CosmicTypeDef {
        key: "Terraform",
        mnemonic: "Technology Engineering Resources Readily Automated",
        description: "Infra / DevOps / provisioning",
    },
    CosmicTypeDef {
        key: "Black Hole",
        mnemonic: "Big Legacy Aspects Consumed",
        description: "Suppression of large code",
    },
    CosmicTypeDef {
        key: "Wormhole",
        mnemonic: "Weaving or Reconnecting Modules",
        description: "Fusion of branches or modules",
    },
    CosmicTypeDef {
        key: "Big Bang",
        mnemonic: "Birth of Initial Greatness",
        description: "Commit initial or new grand feature",
    },
    CosmicTypeDef {
        key: "Launch",
        mnemonic: "Lifting Application Upward",
        description: "Deployment / release",
    },
    CosmicTypeDef {
        key: "Lightspeed",
        mnemonic: "Lightening Speed Enhancements",
        description: "Lightening speed enhancements",
    },
    CosmicTypeDef {
        key: "Mission Control",
        mnemonic: "Managing Changes, Issues, Scope, Teamwork, On Time",
        description: "Management & roadmap",
    },
    CosmicTypeDef {
        key: "Spacewalk",
        mnemonic: "Swift Work Above Limits, Keeping Systems Extra Safe",
        description: "Hotfix urgent in production",
    },
    CosmicTypeDef {
        key: "Moon Landing",
        mnemonic: "Major Leaps Over Night",
        description: "Grand step",
    },
    CosmicTypeDef {
        key: "First Contact",
        mnemonic: "Forge Initial Connections",
        description: "New intégration or connexion",
    },
    CosmicTypeDef {
        key: "Interstellar Communication",
        mnemonic: "Informing, Sharing, Teaching…",
        description: "Amélioration docs/communication (wiki, guides)",
    },
    CosmicTypeDef {
        key: "Solar Eclipse",
        mnemonic: "Sun Escapes, Legacy Code Lurks",
        description: "Mask temporary functionality",
    },
    CosmicTypeDef {
        key: "Supernova",
        mnemonic: "Sudden Unbelievable Performance Revolution",
        description: "Major transformation",
    },
    CosmicTypeDef {
        key: "Meteor Shower",
        mnemonic: "Many Edits, Tiny Overall Result",
        description: "Serial tiny overall",
    },
    CosmicTypeDef {
        key: "Cosmic Dawn",
        mnemonic: "Creating Original, Simple, Minimal Initial Draft",
        description: "Implémentation & initialization of feature",
    },
    CosmicTypeDef {
        key: "Solar Storm",
        mnemonic: "Sudden Transformations Occur Rapidly",
        description: "Modifications Rapidly with impacts",
    },
    CosmicTypeDef {
        key: "Lunar Transit",
        mnemonic: "Little Update, Now Adjustments Require Testing",
        description: "Changement temporary minor",
    },
    CosmicTypeDef {
        key: "Perihelion",
        mnemonic: "Perfect Ending… Near Goal",
        description: "Near objectives",
    },
    CosmicTypeDef {
        key: "Aphelion",
        mnemonic: "Away From Perfection… Overhaul",
        description: "Upgrade massive",
    },
    CosmicTypeDef {
        key: "White Dwarf",
        mnemonic: "Writing, Improving, Detailed Documentation For All",
        description: "Commentaries improving, more detailed documentation",
    },
    CosmicTypeDef {
        key: "Red Giant",
        mnemonic: "Refactoring, Enhancing, Growing, Increasing",
        description: "Feature very important of an extension",
    },
    CosmicTypeDef {
        key: "Neutron Star",
        mnemonic: "New Efficient Utility… Optimization",
        description: "Optimisation for an utility",
    },
    CosmicTypeDef {
        key: "Binary Star",
        mnemonic: "Bringing In New And Revised… Integrated Results",
        description: "Fusion/agrégation de fonctionnalités",
    },
    CosmicTypeDef {
        key: "Brown Dwarf",
        mnemonic: "Barely Developed… Ongoing Development",
        description: "Prototype / WIP",
    },
    CosmicTypeDef {
        key: "Quark Star",
        mnemonic: "Questionable, Unstable… Experiment",
        description: "Experiment and unstable",
    },
    CosmicTypeDef {
        key: "Rogue Planet",
        mnemonic: "Refactoring Or Generating Operations, Unique Path",
        description: "Refactoring",
    },
    CosmicTypeDef {
        key: "Stellar Nursery",
        mnemonic: "Starting To Enhance… New Requirements",
        description: "Création de nouveaux composants",
    },
    CosmicTypeDef {
        key: "Planetary Nebula",
        mnemonic: "Pruning, Leaving… Totally Removed",
        description: "Dépréciation / suppression of component",
    },
    CosmicTypeDef {
        key: "Globular Cluster",
        mnemonic: "Gathering, Linking… Lots of Adjustments",
        description: "A lots of coherent changes",
    },
    CosmicTypeDef {
        key: "Void",
        mnemonic: "Vanished, Obliterated, Irrelevant, Deleted",
        description: "Suppression de module/feature devenue inutile",
    },
    CosmicTypeDef {
        key: "Gravity",
        mnemonic: "Glitch Resolution… Troubleshooting Yielding",
        description: "Conflict resolution",
    },
    CosmicTypeDef {
        key: "Dark Matter",
        mnemonic: "Debugging And Resolving Mysterious Attributes",
        description: "Bug mystery",
    },
    CosmicTypeDef {
        key: "Time Dilation",
        mnemonic: "Time Is Dilated… Time-Saving",
        description: "Improve execution time",
    },
    CosmicTypeDef {
        key: "Spacetime",
        mnemonic: "Scheduling, Planning, Coordinating Time",
        description: "Scheduling Planning",
    },
    CosmicTypeDef {
        key: "Gravitational Lensing",
        mnemonic: "Gravity Redirects Light…",
        description: "Project redirection",
    },
    CosmicTypeDef {
        key: "Cosmic String",
        mnemonic: "Connecting Our Sections… Interlinking",
        description: "Modules interconnection",
    },
    CosmicTypeDef {
        key: "Quantum Fluctuation",
        mnemonic: "Quick Unpredictable Adjustments",
        description: "Small modification",
    },
    CosmicTypeDef {
        key: "Hawking Radiation",
        mnemonic: "Hastily… Obliterating Noise",
        description: "Issues fixed",
    },
    CosmicTypeDef {
        key: "Quantum Entanglement",
        mnemonic: "Linked Adjustments",
        description: "Couplage fort entre parties",
    },
    CosmicTypeDef {
        key: "Gravitational Redshift",
        mnemonic: "Gravity Reduces Efficiency…",
        description: "Functionality decrement",
    },
    CosmicTypeDef {
        key: "Space Probe",
        mnemonic: "Surveying, Planning, Analysing, Checking",
        description: "Expérimentation/évaluation technique",
    },
    CosmicTypeDef {
        key: "Space Station",
        mnemonic: "Setting Up The Area, Testing In Orbit",
        description: "Setting up env variables",
    },
    CosmicTypeDef {
        key: "Rocket Launch",
        mnemonic: "Releasing Our Code… Production",
        description: "Launch app in prod",
    },
    CosmicTypeDef {
        key: "Space Elevator",
        mnemonic: "Streamlined Access… Lifting Entries",
        description: "Api online",
    },
];

fn cli() -> ArgMatches {
    Command::new("teams")
        .subcommand(
            Command::new("devel")
                .about("developer mode")
                .subcommand(Command::new("commit").about("Edit a commit message"))
                .subcommand(Command::new("diff").about("Edit a commit message"))
        )
        .get_matches()
}
fn main() -> ExitCode {
    let app = cli();

    if let Some(devel) = app.subcommand_matches("devel") {
        if devel.subcommand_matches("commit").is_some() {
            exit(launch_commiter());
        } else if devel.subcommand_matches("diff").is_some() {
            exit(launch_diff())
        }
    }
    exit(1);
}

fn launch_diff() -> i32 {
    exit(
        std::process::Command::new("git")
            .args(&["diff", "-p"])
            .current_dir(".")
            .spawn()
            .expect("failed to find git")
            .wait_with_output()
            .expect("failed to find less")
            .status
            .code().unwrap(),
    )
}

fn launch_commiter() -> i32 {
    let mut data: Vec<String> = Vec::new();
    COSMIC_TYPES.iter().for_each(|x| {
        data.push(format!(
            "{}: {}",
            x.key.to_string(),
            x.description.to_string()
        ));
    });
    let types = Select::new("Select a commit types", data.to_vec())
        .prompt()
        .expect("failed to get types")
        .to_string();

    let body = Editor::new("please enter your commit message : ")
        .with_editor_command("vim".as_ref())
        .prompt()
        .expect("Failed to get body")
        .to_string();
    let t = types.split(":").collect::<Vec<&str>>();
    exit(
        std::process::Command::new("git")
            .args(&[
                "commit",
                "-m",
                format!("{}\n\n{body}\n\n", t.first().expect("failed to get type")).as_str(),
            ])
            .current_dir(".")
            .spawn()
            .expect("failed to get git")
            .wait_with_output()
            .expect("failed to write commit")
            .status
            .code()
            .unwrap(),
    );
}
