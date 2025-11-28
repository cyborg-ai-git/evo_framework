// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

namespace EvoFramework.AI
{
    /// <summary>
    /// Similar to IAiEntity, but specifically for enumerations.
    /// </summary>
    public interface IAiEnum : IEvo
    {
        static string GetAiSchema() => throw new System.NotImplementedException();
        string ToAi();
        static IAiEnum FromAi(string code) => throw new System.NotImplementedException();
    }
}
