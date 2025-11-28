// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "../ID.h"
#include "IControl.generated.h"

/**
 * Defines the core lifecycle control interface for objects.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIControl : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIControl : public IID
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoInit();

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoStart();

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoStop();
};
