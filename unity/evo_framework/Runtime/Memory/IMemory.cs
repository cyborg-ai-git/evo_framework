// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System.Collections.Generic;

namespace EvoFramework.Memory
{
    /// <summary>
    /// Represents core foundational operations for managing entity collections.
    /// </summary>
    public interface IMemory<V> where V : Entity.IEntity
    {
        void DoSet(V entity);
        void DoSetWithId(TypeID id, V entity);
        V DoGet(TypeID id);
        List<V> DoQuery<Q>(Q query) where Q : IQuery<V>;
        void DoDel(TypeID id);
        void DoClear();
        byte[] ToBytes();
        static IMemory<V> FromBytes(byte[] data) => throw new System.NotImplementedException();
    }
}
