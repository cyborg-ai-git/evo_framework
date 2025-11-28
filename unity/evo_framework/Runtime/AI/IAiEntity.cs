// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

namespace EvoFramework.AI
{
    /// <summary>
    /// An interface for entities that need to be compatible with AI systems.
    /// </summary>
    public interface IAiEntity : IEvo
    {
        static string GetAiSchema() => throw new System.NotImplementedException();
        string ToAi(byte level);
        static IAiEntity FromAi(string aiEntity, byte level) => throw new System.NotImplementedException();
    }
}
