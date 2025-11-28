# EVO Framework - TypeScript/WebAssembly Implementation

<img src="https://avatars.githubusercontent.com/u/129898917?v=4" alt="cyborgai" width="128" height="128">

---

## [CyborgAI](https://github.com/cyborg-ai-git)

---

> ⚠️ **BETA DISCLAIMER**: The EVO framework AI is currently in beta version. The documentation may change.

---

## Overview

This is the TypeScript/WebAssembly implementation of the EVO Framework, providing type-safe interfaces for building evolutionary, modular, and scalable web applications.

### Features

- Interface-based architecture
- Union types for variant error messages
- BigInt for 64-bit integer support
- Uint8Array for binary data handling
- Promise-based asynchronous operations
- Full TypeScript type definitions

### Core Components

- **IEvo**: Evolutionary versioning interface
- **ID**: Entity identifier management
- **ITime**: Time-related information management
- **IEntity**: Base entity for data modeling
- **IControl**: Lifecycle control interface
- **IBridge**: Connection and data transfer management
- **IGui**: GUI component interface
- **IMemory**: Entity collection management
- **IAiApi, IAiEntity, IAiEnum**: AI integration interfaces

---

## Installation

Install dependencies:

```bash
npm install
```

Build the project:

```bash
npm run build
```

---

## Testing

Run tests using Jest:

```bash
npm test
```

Run tests with coverage:

```bash
npm test -- --coverage
```

Watch mode for development:

```bash
npm test -- --watch
```

---

## Benchmarking

This project uses [Benchmark.js](https://benchmarkjs.com/) for performance testing.

Run benchmarks:

```bash
npm run bench
```

Benchmarks measure:
- Type creation performance
- Error message instantiation
- Memory allocation patterns

---

## License
**[CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International](../../LICENSE.txt)**

---

## Links
- [CyborgAI Website](https://cyborgai.fly.dev)
- [GitHub](https://github.com/cyborg-ai-git)

---
