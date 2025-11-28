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
     * Similar to IAiEntity, but specifically for enumerations.
     */
    class IAiEnum : public IEvo {
    public:
        virtual ~IAiEnum() = default;

        static const char* get_ai_schema();

        virtual std::string to_ai() const = 0;

        static std::shared_ptr<IAiEnum> from_ai(const std::string& code);
    };

} // namespace evo_framework
