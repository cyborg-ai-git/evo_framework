/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <string>
#include "../IEvo.hpp"

namespace evo_framework {

    /**
     * An interface for entities that need to be compatible with AI systems.
     */
    class IAiEntity : public IEvo {
    public:
        virtual ~IAiEntity() = default;

        static std::string get_ai_schema();

        virtual std::string to_ai(uint8_t level) const = 0;

        static std::shared_ptr<IAiEntity> from_ai(const std::string& ai_entity, uint8_t level);
    };

} // namespace evo_framework
