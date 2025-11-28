# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from dataclasses import dataclass
from typing import Union
from .i_evo import IEvo
from .enum_error import EnumError
from .. import EVO_VERSION

@dataclass
class SimpleErrorMessage(IEvo):
    error: EnumError
    message: str

    @staticmethod
    def evo_version() -> int:
        return EVO_VERSION

    def get_evo_version(self) -> int:
        return EVO_VERSION

    def __str__(self) -> str:
        return f"{self.error}: {self.message}"

@dataclass
class StackErrorMessage(IEvo):
    error: EnumError
    message: str
    stack: str

    @staticmethod
    def evo_version() -> int:
        return EVO_VERSION

    def get_evo_version(self) -> int:
        return EVO_VERSION

    def __str__(self) -> str:
        return f"{self.error}: {self.message}"

@dataclass
class AiErrorMessage(IEvo):
    error: EnumError
    evo_version_val: int
    level: int
    line: int
    message: str

    @staticmethod
    def evo_version() -> int:
        return EVO_VERSION

    def get_evo_version(self) -> int:
        return EVO_VERSION

    def __str__(self) -> str:
        return f"{self.error} for {self.evo_version_val} [{self.level} {self.line}]: {self.message}"

# Union type for EnumErrorMessage
EnumErrorMessage = Union[SimpleErrorMessage, StackErrorMessage, AiErrorMessage]
