# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from ..i_evo import IEvo

class IAiEntity(IEvo, ABC):
    """
    Interface for entities that need to be compatible with AI systems.
    """

    @staticmethod
    @abstractmethod
    def get_ai_schema() -> str:
        """
        Returns the schema of the entity for AI consumption.

        Returns:
            str: Schema string.
        """
        pass

    @abstractmethod
    def to_ai(self, level: int) -> str:
        """
        Converts the entity to an AI-friendly string format.

        Args:
            level (int): Detail level.

        Returns:
            str: AI representation.
        """
        pass

    @classmethod
    @abstractmethod
    def from_ai(cls, ai_entity: str, level: int) -> 'IAiEntity':
        """
        Creates an entity from an AI-generated string.

        Args:
            ai_entity (str): AI representation string.
            level (int): Detail level.

        Returns:
            IAiEntity: New entity instance.
        """
        pass
