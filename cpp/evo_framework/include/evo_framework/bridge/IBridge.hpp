/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <future>
#include <vector>
#include <optional>
#include "../ID.hpp"
#include "../EnumError.hpp"

namespace evo_framework {

    using TypeBridgeKind = uint8_t;

    /**
     * Provides functionality for managing connections and data transfer between components.
     */
    class IBridge : public ID {
    public:
        virtual ~IBridge() = default;

        virtual TypeBridgeKind get_bridge_kind() const = 0;

        virtual bool is_connected() const = 0;

        virtual std::future<void> do_init() = 0;

        virtual std::future<void> do_connect() = 0;

        virtual std::future<void> do_disconnect(std::optional<TypeID> id_client) = 0;

        virtual std::future<void> do_send(const TypeID& id_peer_to, const std::vector<uint8_t>& data) = 0;
    };

} // namespace evo_framework
