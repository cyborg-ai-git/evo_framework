// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

namespace EvoFramework
{
    /// <summary>
    /// The IQuery interface defines the structure for creating query objects.
    /// </summary>
    public interface IQuery<V> where V : Entity.IEntity
    {
        bool Matches(TypeID key, V value);
    }
}
