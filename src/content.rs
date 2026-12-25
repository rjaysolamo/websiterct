use serde::Serialize;

pub const GITHUB: &str = "https://github.com/rjaysolamo";
pub const EMAIL: &str = "rjaysolamo@gmail.com";
// Reused from the owner's existing public portfolio configuration.
pub const LINKEDIN: &str = "https://www.linkedin.com/in/rjaysolamo";

/// Static, owner-supplied copy; repository links were checked on 2026-10-23.
#[derive(Clone, Copy, Serialize)]
pub struct Project {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub features: &'static [&'static str],
    pub stack: &'static [&'static str],
    pub status: &'static str,
    pub note: &'static str,
    pub repository: Option<&'static str>,
    pub related_source: Option<(&'static str, &'static str)>,
    pub demo: Option<&'static str>,
    pub visual: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        name: "DANAI",
        category: "Rust AI Engineering",
        description: "A Rust-first coding agent focused on repository understanding, dependency-aware task execution, controlled tool access, and safe code changes.",
        features: &["Typed tool gateway and capability registry", "Dependency-aware task orchestration", "Isolated workspace and approved patch lifecycle", "Repository inspection and engineering workflows"],
        stack: &["Rust", "Tokio", "AI Agents", "Git"],
        status: "Active Development",
        note: "An evolving engineering project. Capabilities are presented as development goals and implementation areas, not as claims of a finished autonomous production system.",
        repository: Some("https://github.com/rjaysolamo/DANAI"),
        related_source: None, demo: None, visual: "reputation",
    },
    Project {
        name: "InDexAI",
        category: "Blockchain Intelligence",
        description: "A blockchain investigation platform focused on indexing transactions, tracing wallet-to-wallet flows, clustering activity, and presenting transaction provenance.",
        features: &["Solana-first transaction indexing", "Wallet and token transfer tracing", "Transaction clustering and provenance", "Resumable address history indexing"],
        stack: &["Rust", "Solana", "PostgreSQL", "Next.js"],
        status: "Active Development",
        note: "Investigation and visualization capabilities are under active development; this is not presented as a completed forensic product.",
        repository: Some("https://github.com/rjaysolamo/InDexAI"),
        related_source: None, demo: None, visual: "governance",
    },
    Project {
        name: "Katang",
        category: "Rust Graphics & Animation",
        description: "A Rust-native animation engine organized as a modular workspace, with cross-platform rendering and accessibility work.",
        features: &["Modular multi-crate architecture", "Rendering backend development", "Cross-platform support", "Accessibility improvements"],
        stack: &["Rust", "Graphics", "Animation", "Cross-platform"],
        status: "Active Development",
        note: "A work-in-progress engine. Platform rendering and accessibility capabilities are tracked as engineering milestones.",
        repository: Some("https://github.com/rjaysolamo/Katang"),
        related_source: None, demo: None, visual: "payment",
    },
    Project {
        name: "Patingog",
        category: "Desktop Audio",
        description: "A cross-platform desktop soundboard built with Rust, featuring persistent audio output and overlapping synthesized sound voices.",
        features: &["Persistent audio output stream", "Overlapping sound playback", "Synthesized sound variations", "Desktop interface built with Dioxus"],
        stack: &["Rust", "CPAL", "Dioxus", "Audio"],
        status: "Active Development",
        note: "A desktop application under active development, with ongoing UI, audio, and cross-platform quality work.",
        repository: Some("https://github.com/rjaysolamo/patingog"),
        related_source: None, demo: None, visual: "credential",
    },
    Project {
        name: "Alimango",
        category: "Systems Infrastructure",
        description: "A Rust-based over-the-air update engine exploring reliable application and system update workflows.",
        features: &["Rust-native update tooling", "Update lifecycle design", "Reliability and failure handling", "Systems-oriented architecture"],
        stack: &["Rust", "Systems Engineering"],
        status: "In Development",
        note: "Project scope and implementation are evolving; consult the repository for current capabilities.",
        repository: Some("https://github.com/rjaysolamo/Alimango"),
        related_source: None, demo: None, visual: "reputation",
    },
];

pub const EXPERIENCE: &[Experience] = &[
    Experience {
        role: "Rust Developer",
        organization: "Tekkio",
        kind: "Development",
        date: "Dates not supplied",
        location: "",
        description: "Rust backend systems, CLI development, node configuration, node logging, and statistics and query systems. Infrastructure and node-related development.",
    },
    Experience {
        role: "Smart Contract Developer",
        organization: "Reverion Technology",
        kind: "Development",
        date: "December 2024 – June 2025",
        location: "Davao City, Philippines",
        description: "Smart contracts, blockchain applications, Web3 integration, and backend systems.",
    },
    Experience {
        role: "Core Developer",
        organization: "Davao DeFi Devcore",
        kind: "Community contribution",
        date: "Dates not supplied",
        location: "Davao City, Philippines",
        description: "Blockchain development, Web3 architecture, decentralized applications, and the developer ecosystem. Technical education, talks, and workshops.",
    },
    Experience {
        role: "Co-Founder",
        organization: "Web3 Davao",
        kind: "Community leadership",
        date: "Current status to be verified",
        location: "Davao City, Philippines",
        description: "Web3 developer community, blockchain education, technical events, developer ecosystem, and blockchain projects. Current affiliation awaits confirmation.",
    },
];

pub const COMMUNITIES: &[(&str, &str)] = &[
    (
        "Blockchain Practitioners Association of the Philippines",
        "Community management",
    ),
    ("Base Philippines", "Community contribution"),
    (
        "Core DAO Philippines",
        "Regional ambassador & ecosystem engagement",
    ),
    ("peaq Philippines", "Ambassador & ecosystem participation"),
];

pub const FOCUS: &[(&str, &str)] = &[
    (
        "Zero-Knowledge",
        "Privacy-preserving computation and proof systems.",
    ),
    (
        "MPC",
        "Secure multi-party computation and distributed cryptographic protocols.",
    ),
    (
        "Blockchain Infrastructure",
        "Reliable systems for decentralized applications.",
    ),
    (
        "Rust",
        "High-performance backend and blockchain infrastructure.",
    ),
    (
        "Smart Contract Security",
        "Safer contract architecture and verification.",
    ),
];

// Matches the owner's existing rjay/data/achievements.ts records.
// These are owner-listed placements, not independently verified event results.
pub const ACHIEVEMENTS: &[(&str, &str, &[&str])] = &[
    (
        "Champion",
        "Mindanao Blockchain AI Hackathon",
        &["Blockchain", "AI", "Hackathon"],
    ),
    (
        "Second Place",
        "Base Batches Mindanao",
        &["Blockchain", "AI", "Hackathon"],
    ),
    (
        "Third Place",
        "Sui Builder Program Davao",
        &["Sui", "Move", "Blockchain Development"],
    ),
];

// Selected contributions to repositories maintained outside this portfolio.
// Open pull requests are identified as in progress, not as merged work.
pub const CONTRIBUTIONS: &[(&str, &str, &str, &str)] = &[
    (
        "op-succinct",
        "Merged contribution improving resolved commitment caching in the alt-DA path.",
        "Merged · PR #1074",
        "https://github.com/succinctlabs/op-succinct/pull/1074",
    ),
    (
        "rust-anything",
        "Rust tooling, runtime, HTTP, and developer-experience fixes submitted upstream.",
        "Active pull requests",
        "https://github.com/erkamyaman/rust-anything/pulls?q=is%3Apr+author%3Arjaysolamo",
    ),
    (
        "Optimism",
        "Contributions to the Kona networking and node tooling ecosystem.",
        "Active pull requests",
        "https://github.com/ethereum-optimism/optimism/pulls?q=is%3Apr+author%3Arjaysolamo",
    ),
];

