# ==================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
# ==================================================================================================

from abc import ABC
from .. import EVO_VERSION

class IEvo(ABC):
    """
    Represents an evolutionary versioning trait.

    The `IEvo` trait provides functionality to retrieve version information specific
    to an implementation. It includes a static method to get the global version
    of the framework and an instance method to retrieve the version specific to
    an entity implementing this trait.
    """

    @staticmethod
    def evo_version() -> int:
        """
        Retrieves the global evolutionary version of the framework.

        Returns:
            int: The global version of the framework.
        """
        return EVO_VERSION

    def get_evo_version(self) -> int:
        """
        Retrieves the version of the current instance.

        Returns:
            int: The version specific to the current instance.
        """
        return EVO_VERSION
