/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <string>
#include <memory>
#include <tuple>
#include "../IEvo.hpp"
#include "../ID.hpp"
#include "../entity/IEntity.hpp"

namespace evo_framework {

    /**
     * Defines the interface for interacting with AI capabilities.
     */
    class IAiApi : public IEvo {
    public:
        virtual ~IAiApi() = default;

        virtual std::string get_ai_schemas() const = 0;

        virtual void do_init_ai() = 0;

        virtual std::tuple<TypeID, std::shared_ptr<IEntity>> get_ai_api(uint64_t id_api, const std::string& ai_entity) = 0;
    };

} // namespace evo_framework
