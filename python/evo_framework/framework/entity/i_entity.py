# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from typing import Any, List, Optional
from .i_evo import IEvo
from .i_id import ID
from .i_time import ITime
from .enum_error import EnumError

class IEntity(IEvo, ID, ITime, ABC):
    """
    A base trait representing an object-safe entity for data modeling and persistence.

    The IEntity trait defines core functionality needed for objects that need to be:
    - Uniquely identifiable
    - Version managed
    - Time tracked
    - Serializable/deserializable
    """

    @abstractmethod
    def to_bytes(self) -> bytes:
        """
        Serializes this entity instance into a byte vector.

        Returns:
            bytes: Serialized bytes.
        Raises:
            Exception: If serialization fails (should ideally return Result).
        """
        pass

    @classmethod
    @abstractmethod
    def from_bytes(cls, data: bytes) -> 'IEntity':
        """
        Creates a new entity instance from serialized bytes.

        Args:
            data (bytes): Byte slice containing serialized entity data.

        Returns:
            IEntity: New entity instance.
        """
        pass

    @abstractmethod
    def from_bytes_instance(self, data: bytes) -> 'IEntity':
        """
        Creates a type-erased entity instance from serialized bytes.

        Args:
            data (bytes): Byte slice containing serialized entity data.

        Returns:
            IEntity: New entity instance.
        """
        pass

    @abstractmethod
    def to_string(self) -> str:
        """
        Returns a human-readable string representation of this entity.

        Returns:
            str: The entity's string representation.
        """
        pass
