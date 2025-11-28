// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "EnumError.h"
#include "EnumErrorMessage.generated.h"

UENUM(BlueprintType)
enum class EEnumErrorMessageType : uint8
{
    Simple,
    Stack,
    Ai
};

USTRUCT(BlueprintType)
struct FSimpleErrorMessage
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    EEnumError Error;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    FString Message;
};

USTRUCT(BlueprintType)
struct FStackErrorMessage
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    EEnumError Error;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    FString Message;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    FString StackTrace;
};

USTRUCT(BlueprintType)
struct FAiErrorMessage
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    EEnumError Error;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    uint64 EvoVersion;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    uint8 Level;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    uint32 Line;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    FString Message;
};

/**
 * EnumErrorMessage provides structured error messages.
 */
USTRUCT(BlueprintType)
struct FEnumErrorMessage
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    EEnumErrorMessageType Type;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    FSimpleErrorMessage SimpleError;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    FStackErrorMessage StackError;

    UPROPERTY(BlueprintReadWrite, Category = "EvoFramework")
    FAiErrorMessage AiError;
};
