// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using System;
using System.Diagnostics;
using System.Threading.Tasks;
using EvoFramework; // Assuming the namespace is EvoFramework based on csproj

public class Program
{
    static async Task Main(string[] args)
    {
        if (args.Length == 0)
        {
            Console.WriteLine("Usage: dotnet run -- [test|bench]");
            return;
        }

        string mode = args[0].ToLower();

        try
        {
            if (mode == "test")
            {
                await RunTests();
            }
            else if (mode == "bench")
            {
                await RunBenchmarks();
            }
            else
            {
                Console.WriteLine($"Unknown mode: {mode}");
                Console.WriteLine("Usage: dotnet run -- [test|bench]");
            }
        }
        catch (Exception ex)
        {
            Console.WriteLine($"Error: {ex.Message}");
            Console.WriteLine(ex.StackTrace);
            Environment.Exit(1);
        }
    }

    // Test implementation of IEvo
    public class TestEvo : IEvo
    {
    }

    private static async Task RunTests()
    {
        Console.WriteLine("Running Unity C# Tests...");
        
        // Test IEvo
        var testEvo = new TestEvo();
        Console.WriteLine($"Testing IEvo.GetEvoVersion(): {((IEvo)testEvo).GetEvoVersion()}");
        if (((IEvo)testEvo).GetEvoVersion() != 0) throw new Exception("IEvo.GetEvoVersion() failed");

        // Test EnumError
        Console.WriteLine($"Testing EnumError.InternalError: {(int)EnumError.InternalError}");
        if ((int)EnumError.InternalError != 0) throw new Exception("EnumError.InternalError failed");

        // Test EnumErrorMessage
        var errorMsg = new EnumErrorMessage.Simple { Error = EnumError.InternalError, Message = "Test Message" };
        Console.WriteLine($"Testing EnumErrorMessage: {errorMsg}");
        
        Console.WriteLine("Tests completed successfully.");
        await Task.CompletedTask;
    }

    private static async Task RunBenchmarks()
    {
        Console.WriteLine("Running Unity C# Benchmarks...");
        
        int iterations = 1_000_000;
        Console.WriteLine($"Benchmarking with {iterations} iterations...");

        // Benchmark EnumError access
        var (time, memory) = await TimeOperationAsync(() =>
        {
            var err = EnumError.InternalError;
            return (int)err;
        }, iterations);

        PrintPerformance(iterations, time, 0, memory, 0);
    }

    private static async Task<(double time, long memory)> TimeOperationAsync(Func<int> operation, int iterations)
    {
        long totalMemory = 0;
        Stopwatch stopwatch = Stopwatch.StartNew();

        for (int i = 0; i < iterations; i++)
        {
            totalMemory += operation();
        }

        stopwatch.Stop();
        double totalTime = stopwatch.Elapsed.TotalSeconds;

        return (totalTime, totalMemory);
    }

    private static void PrintPerformance(int iterations, double serializeTime, double deserializeTime, long serializeMemory, long deserializeMemory)
    {
        Console.WriteLine($"Performance Results ({iterations} iterations):");
        Console.WriteLine("- Serialization:");
        Console.WriteLine($"  Total time: {serializeTime:F6} sec | {serializeTime / iterations:F9} s/op");
        Console.WriteLine($"  Total memory allocated: {serializeMemory} bytes | {serializeMemory / iterations} bytes/op");
        Console.WriteLine("- Deserialization:");
        Console.WriteLine($"  Total time: {deserializeTime:F6} sec | {deserializeTime / iterations:F9} s/op");
        Console.WriteLine($"  Total memory allocated: {deserializeMemory} bytes | {deserializeMemory / iterations} bytes/op");
        Console.WriteLine("- Combined:");
        Console.WriteLine($"  Total time: {serializeTime + deserializeTime:F6} sec | {(serializeTime + deserializeTime) / iterations:F9} s/op");
        Console.WriteLine($"  Total memory allocated: {serializeMemory + deserializeMemory} bytes | {(serializeMemory + deserializeMemory) / iterations} bytes/op");
    }
}