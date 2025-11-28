/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <string>
#include <variant>
#include "EnumError.hpp"
#include "IEvo.hpp"

namespace evo_framework {

    struct SimpleErrorMessage : public IEvo {
        EnumError error;
        std::string message;
    };

    struct StackErrorMessage : public IEvo {
        EnumError error;
        std::string message;
        std::string stack;
    };

    struct AiErrorMessage : public IEvo {
        EnumError error;
        uint64_t evo_version_val;
        uint8_t level;
        uint32_t line;
        std::string message;
    };

    using EnumErrorMessage = std::variant<SimpleErrorMessage, StackErrorMessage, AiErrorMessage>;

} // namespace evo_framework
