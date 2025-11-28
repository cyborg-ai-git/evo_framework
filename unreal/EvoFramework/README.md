# EVO Framework - Unreal Engine Implementation

<img src="https://avatars.githubusercontent.com/u/129898917?v=4" alt="cyborgai" width="128" height="128">

---

## [CyborgAI](https://github.com/cyborg-ai-git)

---

> ⚠️ **BETA DISCLAIMER**: The EVO framework AI is currently in beta version. The documentation may change.

---

## Overview

This is the Unreal Engine C++ implementation of the EVO Framework, providing Blueprint-compatible interfaces for building evolutionary, modular, and scalable game systems.

### Features

- `UINTERFACE` and interface class pattern
- `GENERATED_BODY()` macros for Unreal's reflection system
- Blueprint-compatible functions using `UFUNCTION`
- `USTRUCT` and `UENUM` for data types and enumerations
- Proper Unreal naming conventions (U prefix, I prefix)
- Compatible with Unreal Engine 5.x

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

1. Copy the `EvoFramework` plugin to your Unreal project's `Plugins/` directory
2. Regenerate project files
3. Build your project
4. Enable the plugin in **Edit → Plugins**

---

## Testing

### Automation Testing

1. Open your Unreal project
2. Go to **Tools → Test Automation**
3. In the **Automation** tab, expand **EvoFramework**
4. Select tests to run
5. Click **Start Tests**

### Running from Command Line

```bash
UnrealEditor.exe YourProject.uproject -ExecCmds="Automation RunTests EvoFramework" -unattended -nopause -NullRHI -log
```

---

## Performance Testing

Unreal's automation framework includes performance tests:

1. Tests marked with `EAutomationTestFlags::PerfFilter`
2. View results in **Session Frontend → Automation**
3. Performance metrics include:
   - Execution time
   - Memory usage
   - Frame timing

Generate performance reports:

```bash
UnrealEditor.exe YourProject.uproject -ExecCmds="Automation RunTests EvoFramework.Performance" -log
```

---

## License
**[CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International](../../LICENSE.txt)**

---

## Links
- [CyborgAI Website](https://cyborgai.fly.dev)
- [GitHub](https://github.com/cyborg-ai-git)

---
