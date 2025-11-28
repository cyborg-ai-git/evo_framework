# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from typing import TypeVar, Generic, Optional, List
from ..entity.i_entity import IEntity
from ..i_id import TypeID
from ..i_query import IQuery

V = TypeVar('V', bound=IEntity)

class IMemory(Generic[V], ABC):
    """
    The `IMemory` trait represents core foundational operations within the Evo namespace.
    It provides methods to set, retrieve, query, and delete entities in a collection.
    """

    @abstractmethod
    def do_set(self, entity: V) -> None:
        """
        Inserts or updates an entity in the collection.

        Args:
            entity (V): The entity to be added or updated.
        """
        pass

    @abstractmethod
    def do_set_with_id(self, id: TypeID, entity: V) -> None:
        """
        Inserts or updates an entity in the collection with its associated identifier.

        Args:
            id (TypeID): The unique identifier of the entity.
            entity (V): The entity to be added or updated.
        """
        pass

    @abstractmethod
    def do_get(self, id: TypeID) -> Optional[V]:
        """
        Retrieves an entity from the collection based on its identifier.

        Args:
            id (TypeID): The unique identifier of the entity.

        Returns:
            Optional[V]: The entity if found, otherwise None.
        """
        pass

    @abstractmethod
    def do_query(self, query: IQuery) -> List[V]:
        """
        Queries the collection for entities matching the specified query.

        Args:
            query (IQuery): The query object.

        Returns:
            List[V]: A list of entities that match the query criteria.
        """
        pass

    @abstractmethod
    def do_del(self, id: TypeID) -> None:
        """
        Deletes an entity from the collection based on its identifier.

        Args:
            id (TypeID): The unique identifier of the entity to be deleted.
        """
        pass

    @abstractmethod
    def do_clear(self) -> None:
        """
        Clears the collection, removing all entities.
        """
        pass

    @abstractmethod
    def to_bytes(self) -> bytes:
        """
        Serializes the collection into a vector of bytes.

        Returns:
            bytes: Serialized collection.
        """
        pass

    @classmethod
    @abstractmethod
    def from_bytes(cls, data: bytes) -> 'IMemory':
        """
        Deserializes a collection from a slice of bytes.

        Args:
            data (bytes): Serialized collection data.

        Returns:
            IMemory: Deserialized collection.
        """
        pass
