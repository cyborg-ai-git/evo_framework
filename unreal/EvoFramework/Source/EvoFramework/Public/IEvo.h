// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "IEvo.generated.h"

#define EVO_VERSION 0

/**
 * Represents an evolutionary versioning trait.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIEvo : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIEvo
{
    GENERATED_BODY()

public:
    static uint64 EvoVersion() { return EVO_VERSION; }
    
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    uint64 GetEvoVersion() const;
    virtual uint64 GetEvoVersion_Implementation() const { return EVO_VERSION; }
};
