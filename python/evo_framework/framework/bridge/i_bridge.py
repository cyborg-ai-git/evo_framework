# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from typing import Optional
from ..i_id import ID, TypeID
from ..enum_error import EnumError

TypeBridgeKind = int

class IBridge(ID, ABC):
    """
    Defines the core interface for bridge components that enable communication
    between different parts of the system.
    """

    @abstractmethod
    def get_bridge_kind(self) -> TypeBridgeKind:
        """
        Returns the kind/type identifier for this bridge implementation.

        Returns:
            TypeBridgeKind: An identifier representing the bridge type.
        """
        pass

    @abstractmethod
    def is_connected(self) -> bool:
        """
        Checks if the bridge currently has an active connection.

        Returns:
            bool: True if connected, False otherwise.
        """
        pass

    @abstractmethod
    async def do_init(self) -> None:
        """
        Initializes the bridge component with required setup.
        """
        pass

    @abstractmethod
    async def do_connect(self) -> None:
        """
        Establishes a connection through the bridge.
        """
        pass

    @abstractmethod
    async def do_disconnect(self, id_client: Optional[TypeID]) -> None:
        """
        Terminates an existing bridge connection.

        Args:
            id_client (Optional[TypeID]): Optional client ID to disconnect specific client.
        """
        pass

    @abstractmethod
    async def do_send(self, id_peer_to: TypeID, data: bytes) -> None:
        """
        Transmits data to a specific peer through the bridge.

        Args:
            id_peer_to (TypeID): Unique identifier of the destination peer.
            data (bytes): Raw bytes to be transmitted.
        """
        pass
