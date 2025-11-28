# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from typing import TypeVar, Generic
from .entity.i_entity import IEntity
from .i_id import TypeID

V = TypeVar('V', bound=IEntity)

class IQuery(Generic[V], ABC):
    """
    The `IQuery` trait defines the structure for creating query objects that can
    be used to match keys and values in a collection of entities.
    """

    @abstractmethod
    def matches(self, key: TypeID, value: V) -> bool:
        """
        Determines whether the given key-value pair satisfies the query criteria.

        Args:
            key (TypeID): A reference to the key associated with the entity.
            value (V): A reference to the entity.

        Returns:
            bool: True if the key-value pair matches the query criteria, False otherwise.
        """
        pass
