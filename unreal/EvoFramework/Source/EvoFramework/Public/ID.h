// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "ID.generated.h"

USTRUCT(BlueprintType)
struct FTypeID
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    TArray<uint8> Data; // 32 bytes

    FTypeID()
    {
        Data.SetNum(32);
    }
};

/**
 * A trait representing a generic entity with a unique identifier.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UID : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IID
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    FTypeID GetId() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void SetId(const FTypeID& InId);
};
