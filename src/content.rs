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
        description: "An early-stage Rust engineering agent for repository inspection, source analysis, task planning, bounded verification, and reviewable patch proposals.",
        features: &["Read-only repository inventory and Rust source analysis", "Bounded task-plan validation and proposal runtime", "Policy and audit contracts with typed verification checks", "Linux-isolated Cargo verification and reviewed patch proposals"],
        stack: &["Rust", "Tokio", "AI Agents", "Git"],
        status: "Active Development",
        note: "Early-stage foundation: full orchestration, general-purpose workers, durable approved patch application, and end-to-end autonomous execution are not yet complete.",
        repository: Some("https://github.com/rjaysolamo/DANAI"),
        related_source: None, demo: None, visual: "reputation",
    },
    Project {
        name: "InDexAI",
        category: "Blockchain Intelligence",
        description: "A multi-chain blockchain indexing and investigation tool that organizes transaction, token-transfer, wallet, and fund-flow data for tracing on-chain activity.",
        features: &["Ethereum transaction and ERC-20 transfer indexing", "Solana SPL Token and Token-2022 transfer decoding", "Fund-flow generation, address labels, and REST API", "Additional Bitcoin, Zcash, and Monero public-data integrations with different coverage"],
        stack: &["Rust", "Solana", "PostgreSQL", "Next.js"],
        status: "Active Development",
        note: "Active development. Chain coverage is uneven; multi-hop fund-flow tracing is not yet available for every chain, and the project is not a production-grade forensic platform.",
        repository: Some("https://github.com/rjaysolamo/InDexAI"),
        related_source: None, demo: None, visual: "governance",
    },
    Project {
        name: "Katang",
        category: "Rust Graphics & Animation",
        description: "An experimental Rust-native animation engine with a shared deterministic core, typed motion primitives, a CPU reference renderer, and platform rendering adapters.",
        features: &["Typed easing, interpolation, tween, timeline, spring, and keyframe crates", "Deterministic animation lifecycle and host-driven frame timing", "CPU reference renderer and WebAssembly Canvas 2D host", "Android GLES and iOS Metal adapters; physical-device GPU validation remains separate"],
        stack: &["Rust", "Graphics", "Animation", "Cross-platform"],
        status: "Active Development",
        note: "Experimental and under active development. Cross-compilation and host tests do not establish physical-device GPU parity; Android and iOS device validation remains open.",
        repository: Some("https://github.com/rjaysolamo/Katang"),
        related_source: None, demo: None, visual: "payment",
    },
    Project {
        name: "Patingog",
        category: "Desktop Audio",
        description: "A Rust-powered mechanical-keyboard sound engine for macOS, Windows, and Linux, pairing synthesized switch sounds with privacy-conscious keyboard input and a desktop control panel.",
        features: &["Twenty synthesized sound profiles with live preview and profile switching", "Persistent CPAL audio output with eight overlapping voices", "macOS, Windows, and Linux press/release input adapters", "Dioxus desktop controls, system tray, device selection, and audio diagnostics"],
        stack: &["Rust", "CPAL", "Dioxus", "Audio"],
        status: "Active Development",
        note: "Monitoring starts only after explicit user action. Input adapters emit press/release actions only; typed text and key history are not captured, stored, or transmitted.",
        repository: Some("https://github.com/rjaysolamo/patingog"),
        related_source: None, demo: None, visual: "credential",
    },
];

pub struct Experience {
    pub role: &'static str,
    pub organization: &'static str,
    pub kind: &'static str,
    pub date: &'static str,
    pub location: &'static str,
    pub description: &'static str,
}

pub const EXPERIENCE: &[Experience] = &[
    Experience {
        role: "Rust Developer",
        organization: "Tekkio, LLC.",
        kind: "Full-time · Development",
        date: "August 2025 – January 2026 · 6 months",
        location: "United States",
        description: "Developed Rust backend infrastructure and CLI tooling for node operations, including node configuration, logging and monitoring, system statistics, and query-related functionality.",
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
        role: "Devcore",
        organization: "Davao DeFi Community",
        kind: "Seasonal · Community contribution",
        date: "August 2025 – November 2026 · 1 year 4 months",
        location: "Davao City, Philippines · Hybrid",
        description: "Contributed to the Davao Web3 ecosystem through community discussions, workshops, technical sessions, and educational initiatives. Focused on helping developers and students understand blockchain technology, supporting developer adoption, and strengthening the local Web3 community.",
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

