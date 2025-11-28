// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "../ID.h"
#include "IBridge.generated.h"

/**
 * Provides functionality for managing connections and data transfer.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIBridge : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIBridge : public IID
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    uint8 GetBridgeKind() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    bool IsConnected() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoInit();

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoConnect();

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoDisconnect(const FTypeID& IdClient);

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoSend(const FTypeID& IdPeerTo, const TArray<uint8>& Data);
};
