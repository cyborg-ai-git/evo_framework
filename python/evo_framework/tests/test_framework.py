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


def test_evo_version():
    """Test that EVO_VERSION is correctly defined."""
    assert EVO_VERSION == 0


def test_type_id_size():
    """Test that TypeID has correct size."""
    id_val: TypeID = bytes([0] * 32)
    assert len(id_val) == 32


def test_enum_error_values():
    """Test EnumError enumeration values."""
    assert EnumError.InternalError.value == 0
    assert EnumError.NotValidKeypair.value == 1
    assert EnumError.NotValidPk.value == 2


def test_simple_error_message():
    """Test SimpleErrorMessage creation."""
    error = SimpleErrorMessage(
        error=EnumError.InternalError,
        message="Test error"
    )
    assert error.error == EnumError.InternalError
    assert error.message == "Test error"


def test_stack_error_message():
    """Test StackErrorMessage creation."""
    error = StackErrorMessage(
        error=EnumError.NotValidApi,
        message="API error",
        stack="Stack trace here"
    )
    assert error.error == EnumError.NotValidApi
    assert error.message == "API error"
    assert error.stack == "Stack trace here"


def test_ai_error_message():
    """Test AiErrorMessage creation."""
    error = AiErrorMessage(
        error=EnumError.NotValidData,
        evo_version_val=1,
        level=2,
        line=42,
        message="AI error"
    )
    assert error.error == EnumError.NotValidData
    assert error.evo_version_val == 1
    assert error.level == 2
    assert error.line == 42
    assert error.message == "AI error"


if __name__ == "__main__":
    pytest.main([__file__, "-v"])
