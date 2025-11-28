// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "../IEvo.h"
#include "IAiEnum.generated.h"

/**
 * Similar to IAiEntity, but specifically for enumerations.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIAiEnum : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIAiEnum : public IIEvo
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework|AI")
    FString GetAiSchema() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework|AI")
    FString ToAi() const;

    // Static method would need specific implementation
    // static IAiEnum* FromAi(const FString& Code);
};
