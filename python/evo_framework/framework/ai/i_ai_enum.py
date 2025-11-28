# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from ..i_evo import IEvo

class IAiEnum(IEvo, ABC):
    """
    Interface for enumerations that need to be compatible with AI systems.
    """

    @staticmethod
    @abstractmethod
    def get_ai_schema() -> str:
        """
        Returns the schema of the enum for AI consumption.

        Returns:
            str: Schema string.
        """
        pass

    @abstractmethod
    def to_ai(self) -> str:
        """
        Converts the enum to an AI-friendly string format.

        Returns:
            str: AI representation.
        """
        pass

    @classmethod
    @abstractmethod
    def from_ai(cls, code: str) -> 'IAiEnum':
        """
        Creates an enum from an AI-generated string.

        Args:
            code (str): AI representation string.

        Returns:
            IAiEnum: New enum instance.
        """
        pass
