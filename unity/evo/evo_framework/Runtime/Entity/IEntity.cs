// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System;

namespace EvoFramework.Entity
{
    /// <summary>
    /// A base interface representing an entity for data modeling and persistence.
    /// </summary>
    public interface IEntity : IEvo, ID, ITime
    {
        byte[] ToBytes();
        static IEntity FromBytes(byte[] data) => throw new NotImplementedException();
        IEntity FromBytesInstance(byte[] data);
        string ToString();
    }
}
