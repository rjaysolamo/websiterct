use crate::app::{ProjectCard, SectionHeading};
use crate::content::*;
use leptos::prelude::*;

#[component]
pub(crate) fn About() -> impl IntoView {
    view! {
        <section id="about" class="section about-section" aria-labelledby="about-title"><div class="container about-grid">
            <div><SectionHeading number="01" label="About" title="About Me" id="about-title"/>
                <blockquote>"Building reliable systems and developer tools."</blockquote>
                <p class="mono small muted">"RUST SYSTEMS / BACKEND / BLOCKCHAIN INFRASTRUCTURE"</p>
            </div>
            <div class="about-copy">
                <p class="large-copy about-lead">"I’m "<span class="about-highlight">"Racker Joy Jugalbot"</span>", a "<span class="about-highlight">"Rust Systems & Infrastructure Engineer"</span>" focused on backend systems, developer tooling, and blockchain infrastructure."</p>
                <p>"I build and investigate software across "<span class="about-highlight">"Rust"</span>", "<span class="about-highlight-warm">"Solidity"</span>", and blockchain ecosystems. My work includes backend services, CLI tooling, node operations, transaction data systems, and developer-focused infrastructure. I enjoy working close to the protocol and operating-system layers, where correctness, predictable behavior, and maintainability matter."</p>
                <p>"I care about the engineering work behind reliable software: understanding unfamiliar codebases, identifying root causes, making focused changes, writing meaningful tests, and explaining technical trade-offs. I aim to deliver code that other engineers can review, operate, and maintain."</p>
                <p>"My interests include "<span class="about-highlight">"distributed systems and cryptography"</span>", including zero-knowledge proofs, digital signatures, hashing, key management, and secure protocol design."</p>
                <p>"I came to software through independent study and practical engineering. I continue to learn by reading source code, contributing to established open-source projects, building systems, and documenting what I learn."</p>
            </div>
            <div class="supporting-statement">
                <p class="eyebrow">"PROFESSIONAL FOCUS"</p>
                <p class="large-copy">"Rust Systems & Infrastructure Engineer"</p>
                <p>"Backend Engineering · Blockchain Infrastructure · Developer Tooling"</p>
            </div>
            <div class="repository-grid">
                <article class="repository"><div><h3>"Systems & Backend"</h3><span class="repository-icon" aria-hidden="true">"{ }"</span></div><p>"Rust services, APIs, asynchronous workloads, CLI tools, database-backed systems, and operational tooling."</p><span class="repo-language">"Rust · Tokio · Axum · PostgreSQL"</span></article>
                <article class="repository"><div><h3>"Reliability Engineering"</h3><span class="repository-icon" aria-hidden="true">"✓"</span></div><p>"Root-cause investigation, focused fixes, unit and integration tests, CI, observability, and failure-path validation."</p><span class="repo-language">"Testing · CI/CD · Linux · Docker"</span></article>
                <article class="repository"><div><h3>"Blockchain Infrastructure"</h3><span class="repository-icon" aria-hidden="true">"◇"</span></div><p>"On-chain data processing, protocol integrations, smart contracts, transaction indexing, and security-minded design."</p><span class="repo-language">"Solana · EVM · Solidity · Cryptography"</span></article>
            </div>
            <div class="about-copy">
                <p class="eyebrow">"HOW I APPROACH ENGINEERING"</p>
                <p>"1. Understand the existing system and its constraints before changing code."</p>
                <p>"2. Find and explain the root cause instead of hiding symptoms."</p>
                <p>"3. Keep changes scoped, readable, and aligned with the project's conventions."</p>
                <p>"4. Verify behavior with relevant tests, formatting, linting, and CI."</p>
                <p>"5. Document trade-offs and leave the codebase easier for the next engineer to maintain."</p>
            </div>
        </div></section>
    }
}

#[component]
pub(crate) fn Projects() -> impl IntoView {
    view! {
        <section id="projects" class="section container" aria-labelledby="projects-title">
            <div class="section-top"><div><SectionHeading number="02" label="Personal Projects" title="My Projects" id="projects-title"/><p class="section-description">"Projects I own and build. Each card links to its source repository."</p></div><a class="text-link" href="https://github.com/rjaysolamo?tab=repositories">"All repositories ↗"</a></div>
            <div class="projects">{PROJECTS.iter().copied().enumerate().map(|(index, project)| view! { <ProjectCard project index/> }).collect_view()}</div>
        </section>
    }
}

#[component]
pub(crate) fn OpenSource() -> impl IntoView {
    view! {
        <section id="open-source" class="section container" aria-labelledby="open-source-title">
            <div class="section-top"><div><SectionHeading number="03" label="Open-Source Contributions" title="Work Beyond My Repositories" id="open-source-title"/><p class="section-description">"Selected contributions to projects maintained by other teams. Merged work and open pull requests are identified separately."</p></div><a class="button secondary" href=GITHUB>"@rjaysolamo ↗"</a></div>
            <div class="repository-grid">{CONTRIBUTIONS.iter().map(|(project, description, status, url)| view! {
                <article class="repository"><div><h3><a href=*url>{*project}<span aria-hidden="true">" ↗"</span></a></h3><span class="repository-icon" aria-hidden="true">"{ }"</span></div><p>{*description}</p><span class="repo-language">{*status}</span></article>
            }).collect_view()}</div>
        </section>
    }
}

#[component]
pub(crate) fn ExperienceSection() -> impl IntoView {
    view! {
        <section id="experience" class="section experience-section" aria-labelledby="experience-title"><div class="container">
            <SectionHeading number="04" label="Experience" title="Professional Experience" id="experience-title"/>
            <p class="section-description">"Professional engineering roles, with responsibilities described separately from community leadership and ecosystem participation."</p>
            <div class="experience-list">{EXPERIENCE.iter().filter(|experience| !experience.kind.contains("Community") && !experience.kind.contains("leadership")).map(|experience| view! {
                <article class="experience-row"><div class="experience-date"><span class="kind">{experience.kind}</span><p>{experience.date}</p>{(!experience.location.is_empty()).then(|| view! { <p>{experience.location}</p> })}</div><div><h3>{experience.role}<span>" — "{experience.organization}</span></h3><p>{experience.description}</p></div></article>
            }).collect_view()}</div>
            <details class="community-details"><summary>"Community Leadership & Ecosystem Contributions"</summary>
                <div class="experience-list">{EXPERIENCE.iter().filter(|experience| experience.kind.contains("Community") || experience.kind.contains("leadership")).map(|experience| view! {
                    <article class="experience-row"><div class="experience-date"><span class="kind">{experience.kind}</span><p>{experience.date}</p>{(!experience.location.is_empty()).then(|| view! { <p>{experience.location}</p> })}</div><div><h3>{experience.role}<span>" — "{experience.organization}</span></h3><p>{experience.description}</p></div></article>
                }).collect_view()}</div>
                <div class="community-grid">{COMMUNITIES.iter().map(|(name, role)| view! { <article><h3>{*name}</h3><p>{*role}</p></article> }).collect_view()}</div>
            </details>
        </div></section>
    }
}

#[component]
pub(crate) fn Contact() -> impl IntoView {
    view! {
        <section id="contact" class="section container contact-section" aria-labelledby="contact-title"><div>
            <SectionHeading number="05" label="Contact" title="Let’s Build Something Reliable." id="contact-title"/>
            <p class="large-copy">"Have a Rust, backend, infrastructure, or blockchain engineering problem worth solving? Let’s talk."</p>
            <p>"I’m open to Rust engineering, backend, systems, and blockchain infrastructure roles, as well as thoughtful open-source collaborations. The fastest way to reach me is any channel below."</p>
            <a class="button primary" href=format!("mailto:{EMAIL}")>"Email Me ↗"</a>
        </div><address class="contact-channels"><span class="availability"><span class="live-dot" aria-hidden="true"></span>"Open to opportunities"</span><dl><div><dt>"EMAIL"</dt><dd><a href=format!("mailto:{EMAIL}")>{EMAIL}" ↗"</a></dd></div><div><dt>"GITHUB"</dt><dd><a href=GITHUB>"github.com/rjaysolamo ↗"</a></dd></div><div><dt>"LINKEDIN"</dt><dd><a href=LINKEDIN>"linkedin.com/in/rjaysolamo ↗"</a></dd></div><div><dt>"LOCATION"</dt><dd>"Davao City, Philippines"</dd></div></dl></address></section>
    }
}
