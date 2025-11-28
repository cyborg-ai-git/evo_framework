// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

namespace EvoFramework
{
    public static class Version
    {
        public const ulong EVO_VERSION = 0;
    }

    /// <summary>
    /// Represents an evolutionary versioning trait.
    /// </summary>
    public interface IEvo
    {
        static ulong EvoVersion() => Version.EVO_VERSION;
        ulong GetEvoVersion() => Version.EVO_VERSION;
    }
}
