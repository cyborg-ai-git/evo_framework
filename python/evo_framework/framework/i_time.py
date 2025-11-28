# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC, abstractmethod

# Default type time ULONG unix timestamp utc
TypeTime = int

class ITime(ABC):
    """
    The `ITime` trait provides an interface for managing time-related information in a structured and standardized way.

    Types that implement this trait can store a time value and provide methods to retrieve or update it.
    This is useful for entities that require a concept of time, such as temporal events or time-stamped entries.
    """

    @abstractmethod
    def get_time(self) -> TypeTime:
        """
        Retrieves the time value associated with the entity.

        Returns:
            TypeTime: A value representing the time.
        """
        pass

    @abstractmethod
    def set_time(self, time: TypeTime) -> None:
        """
        Updates the time value associated with the entity.

        Args:
            time (TypeTime): The new time value to set.
        """
        pass
