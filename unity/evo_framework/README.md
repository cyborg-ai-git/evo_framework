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

## Testing

### In Unity Editor

1. Open Unity Editor
2. Go to **Window → General → Test Runner**
3. Click **PlayMode** or **EditMode** tab
4. Select **EvoFramework** tests
5. Click **Run All** or **Run Selected**

### Performance Tests

Performance tests use Unity's **Performance Testing API**:

1. Install the **Performance Testing** package via Package Manager
2. Run performance tests from Test Runner
3. View results in **Window → Analysis → Performance Test Report**

---

## Benchmarking

Unity performance tests measure:
- Method execution time
- Memory allocation
- Frame timing

Configure benchmark iterations in test attributes:

```csharp
[Test, Performance]
public void BenchmarkTest()
{
    Measure.Method(() => { /* code */ })
        .WarmupCount(10)
        .MeasurementCount(100)
        .Run();
}
```

---

## License
**[CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International](../../LICENSE.txt)**

---

## Links
- [CyborgAI Website](https://cyborgai.fly.dev)
- [GitHub](https://github.com/cyborg-ai-git)

---
