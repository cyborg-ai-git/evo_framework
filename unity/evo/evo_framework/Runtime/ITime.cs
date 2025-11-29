// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

namespace EvoFramework
{
    using TypeTime = System.UInt64;

    /// <summary>
    /// Provides an interface for managing time-related information.
    /// </summary>
    public interface ITime
    {
        TypeTime GetTime();
        void SetTime(TypeTime time);
    }
}
