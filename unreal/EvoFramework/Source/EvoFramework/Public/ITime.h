// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "ITime.generated.h"

using FTypeTime = uint64;

/**
 * Provides an interface for managing time-related information.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UITime : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IITime
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    FTypeTime GetTime() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void SetTime(FTypeTime InTime);
};
