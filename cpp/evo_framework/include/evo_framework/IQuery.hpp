/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include "ID.hpp"

namespace evo_framework {

    /**
     * The IQuery trait defines the structure for creating query objects.
     */
    template<typename V>
    class IQuery {
    public:
        virtual ~IQuery() = default;

        virtual bool matches(const TypeID& key, const V& value) const = 0;
    };

} // namespace evo_framework
