// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System;

namespace EvoFramework
{
    public struct TypeID
    {
        public byte[] Data; // 32 bytes
        
        public TypeID(byte[] data)
        {
            if (data.Length != 32)
                throw new ArgumentException("TypeID must be exactly 32 bytes");
            Data = data;
        }
    }

    /// <summary>
    /// A trait representing a generic entity with a unique identifier.
    /// </summary>
    public interface ID
    {
        TypeID GetId();
        void SetId(TypeID id);
    }
}
