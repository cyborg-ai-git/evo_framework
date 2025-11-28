# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

import pytest
from evo_framework.framework.i_evo import EVO_VERSION
from evo_framework.framework.i_id import TypeID
from evo_framework.framework.enum_error import EnumError
from evo_framework.framework.enum_error_message import (
    SimpleErrorMessage,
    StackErrorMessage,
    AiErrorMessage,
)


def test_bench_evo_version(benchmark):
    """Benchmark EVO_VERSION access."""
    result = benchmark(lambda: EVO_VERSION)
    assert result == 0


def test_bench_type_id_creation(benchmark):
    """Benchmark TypeID creation."""
    def create_type_id():
        return bytes([0] * 32)
    
    result = benchmark(create_type_id)
    assert len(result) == 32


def test_bench_simple_error_creation(benchmark):
    """Benchmark SimpleErrorMessage creation."""
    def create_simple_error():
        return SimpleErrorMessage(
            error=EnumError.InternalError,
            message="Test error"
        )
    
    result = benchmark(create_simple_error)
    assert result.error == EnumError.InternalError


def test_bench_stack_error_creation(benchmark):
    """Benchmark StackErrorMessage creation."""
    def create_stack_error():
        return StackErrorMessage(
            error=EnumError.NotValidApi,
            message="API error",
            stack="Stack trace"
        )
    
    result = benchmark(create_stack_error)
    assert result.error == EnumError.NotValidApi


def test_bench_ai_error_creation(benchmark):
    """Benchmark AiErrorMessage creation."""
    def create_ai_error():
        return AiErrorMessage(
            error=EnumError.NotValidData,
            evo_version_val=1,
            level=2,
            line=42,
            message="AI error"
        )
    
    result = benchmark(create_ai_error)
    assert result.error == EnumError.NotValidData


if __name__ == "__main__":
    pytest.main([__file__, "-v", "--benchmark-only"])
