// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System;

namespace EvoFramework
{
    /// <summary>
    /// EnumErrorMessage provides structured error messages.
    /// </summary>
    public abstract class EnumErrorMessage : IEvo
    {
        public class Simple : EnumErrorMessage
        {
            public EnumError Error { get; set; }
            public string Message { get; set; }
        }

        public class Stack : EnumErrorMessage
        {
            public EnumError Error { get; set; }
            public string Message { get; set; }
            public string StackTrace { get; set; }
        }

        public class Ai : EnumErrorMessage
        {
            public EnumError Error { get; set; }
            public ulong EvoVersion { get; set; }
            public byte Level { get; set; }
            public uint Line { get; set; }
            public string Message { get; set; }
        }
    }
}
