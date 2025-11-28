# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from typing import NewType

# Type alias for the unique identifier, typically 32 bytes.
TypeID = bytes

class ID(ABC):
    """
    A trait representing a generic entity with a unique identifier.

    This trait provides methods to retrieve and set the identifier of an entity.
    The identifier is typically a fixed-length byte array (32 bytes).
    """

    @abstractmethod
    def get_id(self) -> TypeID:
        """
        Get the unique identifier of the entity.

        Returns:
            TypeID: The unique identifier.
        """
        pass

    @abstractmethod
    def set_id(self, id: TypeID) -> None:
        """
        Set the unique identifier of the entity.

        Args:
            id (TypeID): The new unique identifier to be set.
        """
        pass
