# EVO Framework - C++ Implementation

<img src="https://avatars.githubusercontent.com/u/129898917?v=4" alt="cyborgai" width="128" height="128">

---

## [CyborgAI](https://github.com/cyborg-ai-git)

---

> ⚠️ **BETA DISCLAIMER**: The EVO framework AI is currently in beta version. The documentation may change.

---

## Overview

This is the C++ implementation of the EVO Framework, providing a modern header-only library for building evolutionary, modular, and scalable systems.

### Features

- Header-only library for easy integration
- Pure virtual classes for interface definitions
- C++17 `std::variant` for error message types
- Template support for generic types
- Smart pointers (`std::shared_ptr`) for memory management
- `std::future` for asynchronous operations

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

## Building

Build the project using CMake:

```bash
mkdir build && cd build
cmake ..
make
```

---

## Testing

Run tests using Google Test:

```bash
cd build
./evo_tests
```

---

## Benchmarking

This project uses [Google Benchmark](https://github.com/google/benchmark) for performance testing.

Run benchmarks:

```bash
cd build
./evo_benchmarks
```

---

## License
**[CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International](../../LICENSE.txt)**

---

## Links
- [CyborgAI Website](https://cyborgai.fly.dev)
- [GitHub](https://github.com/cyborg-ai-git)

---
