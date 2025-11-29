// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System.Threading.Tasks;

namespace EvoFramework.Gui
{
    /// <summary>
    /// A trait for implementing graphical user interface components.
    /// </summary>
    public interface IGui<TInput, TOutput> : ID, IEvo
    {
        Task OnView();
        Task OnHide();
        TOutput DoView(TInput obj);
        Task DoHide(TInput obj);
        TOutput DoUpdate(TInput obj);
    }
}
