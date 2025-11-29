# EVO Framework - Unity (C#) Implementation

<img src="https://avatars.githubusercontent.com/u/129898917?v=4" alt="cyborgai" width="128" height="128">

---

## [CyborgAI](https://github.com/cyborg-ai-git)

---

> ⚠️ **BETA DISCLAIMER**: The EVO framework AI is currently in beta version. The documentation may change.

---

## Overview

This is the Unity (C#) implementation of the EVO Framework, providing interface-based architecture compatible with Unity game engine.

### Features

- Interface-based architecture
- `Task` for asynchronous operations
- `TypeID` struct with validation
- Abstract classes for variant error types
- Unity-friendly namespace structure
- Compatible with Unity 2020.3 LTS and newer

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

1. Copy the `evo_framework` folder to your Unity project's `Assets/` directory
2. The framework will be automatically detected by Unity

---

## Testing and Benchmarking

The framework includes a standalone console runner for tests and benchmarks, allowing execution without opening the Unity Editor.

### Running Tests

Execute the test runner script:

```bash
./scripts/run_tests.sh
```

This will:
1. Build the `evo_framework` as a DLL.
2. Run the `test_unity` console application in test mode.

### Running Benchmarks

Execute the benchmark runner script:

```bash
./scripts/run_benches.sh
```

This will:
1. Build the `evo_framework` as a DLL.
2. Run the `test_unity` console application in benchmark mode.

### In Unity Editor (Legacy)

You can still use the Unity Test Runner if you import the source code directly into `Assets/`.
1. Open Unity Editor
2. Go to **Window → General → Test Runner**
3. Select **EvoFramework** tests

---

## License
**[CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International](../../LICENSE.txt)**

---

## Links
- [CyborgAI Website](https://cyborgai.fly.dev)
- [GitHub](https://github.com/cyborg-ai-git)

---
