// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System.Threading.Tasks;

namespace EvoFramework.Control
{
    /// <summary>
    /// Defines the core lifecycle control interface for objects.
    /// </summary>
    public interface IControl : ID
    {
        Task DoInit();
        Task DoStart();
        Task DoStop();
    }
}
