// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System.Threading.Tasks;

namespace EvoFramework.Bridge
{
    /// <summary>
    /// Provides functionality for managing connections and data transfer.
    /// </summary>
    public interface IBridge : ID
    {
        byte GetBridgeKind();
        bool IsConnected();
        Task DoInit();
        Task DoConnect();
        Task DoDisconnect(TypeID? idClient);
        Task DoSend(TypeID idPeerTo, byte[] data);
    }
}
