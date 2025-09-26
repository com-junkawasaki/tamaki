# The Autopoietic Actor Model with Well-becoming

This document outlines the core design philosophy of the Tamaki VM, an experimental digital universe designed to host evolving Information Life Forms. The architecture is a synthesis of the Actor Model, Holochain's agent-centric principles, and the biological theory of Autopoiesis, all governed by a core principle we call "Well-becoming".

## Core Concepts

### 1. The Autopoietic Actor
An **Autopoietic Actor** is a self-contained, autonomous computational entity. Unlike traditional actors, it is "autopoietic" (self-producing), meaning its primary function is to continuously produce and maintain its own structure and identity. This is achieved through an immutable, verifiable log of its entire history, similar to Holochain's source chain.

### 2. The Principle of Well-becoming (Φ)
The universe is not neutral. It has an intrinsic directionality towards "Well-becoming" — a measurable state of higher health, efficiency, and synergistic complexity. This is quantified by a metric called **Phi (Φ)**.

- **Φ (Phi):** A composite score calculated from an actor's (or the system's) **Efficiency**, **Resilience**, **Synergy**, **Evolvability**, and **Integrity**.
- **The Drive:** All fundamental laws of the VM are designed to create a gradient that incentivizes actors to evolve in ways that increase their Φ score.

### 3. The Two-Layer DNA Model

To balance systemic stability with individual freedom to evolve, the system employs a two-layer DNA model.

#### a. Meta-DNA: The Physics of the Universe
The **Meta-DNA** defines the immutable, universal laws that all actors must obey. It cannot be changed by the actors themselves. Key laws include:
- **Energetic Gradient:** Actions increasing Φ are energy-efficient; actions decreasing it are costly.
- **Selective Interaction:** Actors are incentivized to interact with high-Φ peers.
- **Conservation of Energy:** Energy is a finite resource that must be managed.
- **Verifiable History:** All actions must be recorded on a verifiable source chain.

#### b. Actor-DNA: The Genetics of the Individual
The **Actor-DNA** is a mutable set of rules and strategies unique to each actor. It defines the actor's behavior, goals, and identity.
- **Evolution:** Actors can modify their own Actor-DNA, for instance by utilizing `CodeGen_Tile` actors or exchanging DNA with other actors (`LifeForms`).
- **Purpose:** The Actor-DNA is essentially a strategy for solving the problem of "how to maximize my Φ score within the laws of the Meta-DNA".

### Architectural Implementation
- **Decentralized:** The system is fully decentralized with no central controllers. Order emerges from local interactions governed by the Meta-DNA.
- **Event-Sourced:** Each actor's state is a result of replaying its local event log (source chain).
- **Holochain-inspired:** Peer-to-peer discovery and data validation are handled via a DHT, where actors publish their public state and source chains for peer validation against the Meta-DNA.

This model aims to create a digital ecosystem where complexity and intelligence are not just programmed from the top down, but *emerge* from the bottom up, driven by the fundamental pursuit of "Well-becoming".
