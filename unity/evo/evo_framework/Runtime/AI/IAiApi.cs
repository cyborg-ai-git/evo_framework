// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System;

namespace EvoFramework.AI
{
    /// <summary>
    /// Defines the interface for interacting with AI capabilities.
    /// </summary>
    public interface IAiApi : IEvo
    {
        string GetAiSchemas();
        void DoInitAi();
        (TypeID, Entity.IEntity) GetAiApi(ulong idApi, string aiEntity);
    }
}
