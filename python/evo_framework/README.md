# EVO Framework - Python Implementation

<img src="https://avatars.githubusercontent.com/u/129898917?v=4" alt="cyborgai" width="128" height="128">

---

## [CyborgAI](https://github.com/cyborg-ai-git)

---

> ⚠️ **BETA DISCLAIMER**: The EVO framework AI is currently in beta version. The documentation may change.

---

## Overview

This is the Python implementation of the EVO Framework, providing abstract base classes (ABCs) for building evolutionary, modular, and scalable systems.

### Features

- Abstract base classes for all framework interfaces
- Comprehensive type hints using `typing` module
- Async/await support for control and bridge interfaces
- Dataclasses for structured error messages
- Full docstrings following NumPy/Google style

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
pip install -r requirements-test.txt
```

---

## Testing

Run the test suite using pytest:

```bash
pytest tests/ -v
```

Run tests with coverage:

```bash
pytest tests/ --cov=evo_framework --cov-report=html
```

---

## Benchmarking

This project uses [pytest-benchmark](https://pytest-benchmark.readthedocs.io/) for performance testing.

Run benchmarks:

```bash
pytest benchmarks/ --benchmark-only
```

Generate benchmark comparison:

```bash
pytest benchmarks/ --benchmark-autosave
```

---

## License
**[CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International](../../LICENSE.txt)**

---

## Links
- [CyborgAI Website](https://cyborgai.fly.dev)
- [GitHub](https://github.com/cyborg-ai-git)

---
