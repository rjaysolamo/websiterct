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

pub struct SkillGroup {
    pub name: &'static str,
    pub skills: &'static [(&'static str, &'static str)],
}

pub const SKILLS: &[SkillGroup] = &[
    SkillGroup {
        name: "Languages",
        skills: &[
            ("Rust", "Primary"),
            ("Solidity", "Strong"),
            ("TypeScript", "Primary · project work"),
            ("JavaScript", "Strong · project work"),
            ("Move", "Working Knowledge"),
        ],
    },
    SkillGroup {
        name: "Blockchain",
        skills: &[
            ("Ethereum / EVM", "Strong"),
            ("Sui", "Working Knowledge"),
            ("Move", "Working Knowledge"),
            ("Smart Contracts", "Strong"),
            ("Web3", "Strong"),
            ("Onchain Applications", "Strong"),
        ],
    },
    SkillGroup {
        name: "Backend Engineering",
        skills: &[
            ("REST APIs", "Strong"),
            ("WebSockets", "Working Knowledge"),
            ("CLI Applications", "Strong"),
            ("Linux", "Strong"),
            ("Git", "Primary"),
            ("Backend Architecture", "Strong"),
        ],
    },
    SkillGroup {
        name: "Cryptography",
        skills: &[
            ("Hash Functions", "Strong"),
            ("SHA Family", "Strong"),
            ("Digital Signatures", "Strong"),
            ("secp256k1", "Working Knowledge"),
            ("EIP-712", "Working Knowledge"),
            ("Merkle Trees", "Strong"),
            ("Zero-Knowledge Proofs", "Exploring"),
            ("MPC", "Exploring"),
        ],
    },
];

// The discrete marks communicate self-described categories, never measured scores.
pub const DASHBOARD: &[(&str, &str, u8)] = &[
    ("Rust", "Primary", 4),
    ("Solidity", "Strong", 3),
    ("TypeScript", "Primary · project work", 4),
    ("Web3", "Primary", 4),
    ("Smart Contracts", "Strong", 3),
    ("Cryptography", "Working Knowledge", 2),
];

pub const PRINCIPLES: &[(&str, &str)] = &[
    (
        "Security First",
        "Design systems with security and failure scenarios in mind.",
    ),
    (
        "Understand the Protocol",
        "Don’t just use the abstraction. Understand what happens underneath it.",
    ),
    (
        "Simple Systems",
        "Prefer clear architecture over unnecessary complexity.",
    ),
    (
        "Verify Everything",
        "Test assumptions, validate data, and verify critical operations.",
    ),
];

pub const LAYERS: &[(&str, &str, &str)] = &[
    (
        "User",
        "intent",
        "Initiates an action and decides what to authorize.",
    ),
    (
        "Frontend",
        "interface",
        "Presents the interface and wallet interaction. Makes the intended action understandable before signing.",
    ),
    (
        "API / Backend",
        "coordinate",
        "Processes requests, validates inputs, and coordinates services without assuming the client is trusted.",
    ),
    (
        "Smart Contract",
        "rules",
        "Enforces onchain business rules and checks authorized state transitions.",
    ),
    (
        "Cryptographic Verification",
        "verify",
        "Validates signatures and proofs as required by the protocol.",
    ),
    (
        "Blockchain",
        "execute",
        "Executes and records transactions under the network’s consensus rules.",
    ),
    (
        "Onchain State",
        "commit",
        "Stores the resulting verifiable state.",
    ),
];

pub const CRYPTO_CONCEPTS: &[(&str, &str)] = &[
    ("Hash functions", "Integrity and commitments"),
    ("Digital signatures", "Authenticity"),
    ("Zero-knowledge proofs", "Privacy"),
    ("MPC", "Distributed trust"),
    ("Merkle trees", "Efficient proofs"),
    ("Finite fields", "Algebraic structure"),
    ("Secure key management", "Custody"),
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

pub struct Repository {
    pub name: &'static str,
    pub description: &'static str,
    pub language: &'static str,
    pub url: &'static str,
}

// Primary languages are GitHub's reported classifications, checked 2026-10-23.
// No counts, popularity metrics, activity graphs, or live API calls.
pub const REPOSITORIES: &[Repository] = &[
    Repository { name: "DANAI", description: "Rust-first coding agent and engineering orchestration project.", language: "Rust", url: "https://github.com/rjaysolamo/DANAI" },
    Repository { name: "InDexAI", description: "Solana-first blockchain transaction indexing, tracing, and investigation.", language: "Rust", url: "https://github.com/rjaysolamo/InDexAI" },
    Repository { name: "Katang", description: "Modular Rust-native animation and rendering engine.", language: "Rust", url: "https://github.com/rjaysolamo/Katang" },
    Repository { name: "Patingog", description: "Rust desktop audio application with synthesized and overlapping sound playback.", language: "Rust", url: "https://github.com/rjaysolamo/patingog" },
    Repository { name: "Alimango", description: "Rust-native over-the-air update engine.", language: "Rust", url: "https://github.com/rjaysolamo/Alimango" },
    Repository { name: "rust-anything", description: "Open-source Rust engineering contributions, issue investigation, and pull requests.", language: "Rust", url: "https://github.com/erkamyaman/rust-anything" },
    Repository { name: "op-succinct", description: "Open-source contributions to succinct proof infrastructure.", language: "Rust", url: "https://github.com/succinctlabs/op-succinct" },
];

pub const WRITING: &[(&str, &str)] = &[
    (
        "Rust systems programming",
        "Learning through practical projects and understanding systems beneath the abstractions.",
    ),
    (
        "Following the flow onchain",
        "Blockchain investigation methodologies and EVM transaction tracing.",
    ),
    (
        "Building reliable backends",
        "Application architecture and smart contract security fundamentals.",
    ),
];
