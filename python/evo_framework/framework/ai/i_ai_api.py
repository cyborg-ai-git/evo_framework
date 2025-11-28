# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from typing import Tuple
from ..i_evo import IEvo
from ..i_id import TypeID
from ..entity.i_entity import IEntity

class IAiApi(IEvo, ABC):
    """
    Interface for interacting with AI capabilities.
    """

    @abstractmethod
    def get_ai_schemas(self) -> str:
        """
        Retrieves the collective schemas of all AI-compatible entities.

        Returns:
            str: JSON schema or similar string representation.
        """
        pass

    @abstractmethod
    def do_init_ai(self) -> None:
        """
        Initializes the AI environment.
        """
        pass

    @abstractmethod
    def get_ai_api(self, id_api: int, ai_entity: str) -> Tuple[TypeID, IEntity]:
        """
        Dynamically retrieves specific AI API instances.

        Args:
            id_api (int): API identifier.
            ai_entity (str): Name of the AI entity.

        Returns:
            Tuple[TypeID, IEntity]: ID and entity instance.
        """
        pass
