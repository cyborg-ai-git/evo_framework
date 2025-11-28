# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod
from typing import TypeVar, Generic
from ..i_evo import IEvo
from ..i_id import ID

Input = TypeVar('Input')
Output = TypeVar('Output')

class IGui(ID, IEvo, Generic[Input, Output], ABC):
    """
    A trait for implementing graphical user interface components.
    """

    async def on_view(self) -> None:
        """
        Handles initialization when the GUI component becomes visible.
        """
        pass

    async def on_hide(self) -> None:
        """
        Handles cleanup when the GUI component is hidden.
        """
        pass

    @abstractmethod
    def do_view(self, obj: Input) -> Output:
        """
        Processes input data when the component becomes visible.

        Args:
            obj (Input): Input data to process.

        Returns:
            Output: Processing result.
        """
        pass

    async def do_hide(self, obj: Input) -> None:
        """
        Processes input data when the component is hidden.

        Args:
            obj (Input): Input data to process.
        """
        pass

    @abstractmethod
    def do_update(self, obj: Input) -> Output:
        """
        Updates the component state with new input data.

        Args:
            obj (Input): Input data for the update.

        Returns:
            Output: Update result.
        """
        pass
