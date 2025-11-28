# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from .i_id import ID
from ..enum_error import EnumError

class IControl(ID, ABC):
    """
    Defines the core lifecycle control interface for objects in the Evo framework.
    """

    async def do_init(self) -> None:
        """
        Initializes the object and its resources.
        """
        pass

    async def do_start(self) -> None:
        """
        Activates the object and begins its operational phase.
        """
        pass

    async def do_stop(self) -> None:
        """
        Deactivates the object and performs cleanup.
        """
        pass
