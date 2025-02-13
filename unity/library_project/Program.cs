// Refactored code

using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using evo_package_test_entity;
using UnityEngine;

public class Program
{


    static async Task Main(string[] args)
    {

        TestEAutomationEntity();
        await TestEAutomationEntityBench();
    }


    private static async void TestEAutomationEntity()
    {
          Console.WriteLine("Testing EAutomationEntity...");

        // Create a new EAutomationEntity instance
        using (var EAutomationEntity = new EAutomationEntity())
        {
            Console.WriteLine("EAutomationEntity instance created.");

            // Test ID property
            byte[] id = new byte[32];
            for (int i = 0; i < 32; i++) id[i] = (byte)i; // Fill with sample data
            EAutomationEntity.Id = id;
            Console.WriteLine($"ID set to: {BitConverter.ToString(EAutomationEntity.Id)}");



            // Test Version property
            Console.WriteLine($"Version: {EAutomationEntity.Version}");

            // Test Time property
            EAutomationEntity.Time = 123456789;
            Console.WriteLine($"Time set to: {EAutomationEntity.Time}");

            // Test AttributeBytes property
            byte[] bytes = { 1, 2, 3, 4, 5 };
            EAutomationEntity.AttributeBytes = bytes;
            Console.WriteLine($"AttributeBytes set to: {BitConverter.ToString(EAutomationEntity.AttributeBytes)}");

            // Test AttributeLanguage property
            EAutomationEntity.AttributeLanguage = "AttributeLanguage_Test";
            Console.WriteLine($"AttributeLanguage set to: {EAutomationEntity.AttributeLanguage}");

            // Test AttributeString property
            EAutomationEntity.AttributeString = "AttributeString_Test";
            Console.WriteLine($"AttributeString set to: {EAutomationEntity.AttributeString}");

            Console.WriteLine($"\nEAutomationEntity ToString: \n{EAutomationEntity}\n");

            // Test serialization and deserialization
            Console.WriteLine("\nTesting serialization and deserialization...");
            byte[] serialized = EAutomationEntity.ToBytes();
            Console.WriteLine($"Serialized data: len:[{serialized.LongLength}], {BitConverter.ToString(serialized).Replace("-", "").ToLower()}");

            using (var deserialized = EAutomationEntity.FromBytes(serialized))
            {
                Console.WriteLine("EAutomationEntity deserialized successfully.");
                Console.WriteLine($"Deserialized ID: {BitConverter.ToString(deserialized.Id).Replace("-", "").ToLower()}");
                Console.WriteLine($"Deserialized Version: {deserialized.Version}");
                Console.WriteLine($"Deserialized Time: {deserialized.Time}");
                Console.WriteLine($"Deserialized AttributeBytes: {BitConverter.ToString(deserialized.AttributeBytes).Replace("-", "").ToLower()}");
                Console.WriteLine($"Deserialized AttributeLanguage: {deserialized.AttributeLanguage}");
                Console.WriteLine($"Deserialized AttributeString: {deserialized.AttributeString}");

            }

            // Test entity attributes
            Console.WriteLine("\nTesting entity attributes...");
            IntPtr entity0 = EAutomationEntity.GetAttributeEntity0();
            Console.WriteLine($"AttributeEntity0 handle: {entity0}");

            IntPtr entity1 = EAutomationEntity.GetAttributeEntity1();
            Console.WriteLine($"AttributeEntity1 handle: {entity1}");

            // Cleanup
            Console.WriteLine("\nTesting complete. Disposing EAutomationEntity instance...");
        }

        Console.WriteLine("EAutomationEntity instance disposed. Exiting program.");
    }

    private static async Task TestEAutomationEntityBench()
    {
        int iterations = 1_000_000; // Number of iterations for benchmarking
        EAutomationEntity eAutomationEntity = new EAutomationEntity();

        // Warmup
        byte[] serialized = eAutomationEntity.ToBytes();
        EAutomationEntity deserialized = EAutomationEntity.FromBytes(serialized);

        // Measure serialization
        var (serializeTime, serializeMemory) = await TimeOperationAsync(() =>
        {
            byte[] bytes = eAutomationEntity.ToBytes();
            return bytes.Length; // Return the size of the serialized data
        }, iterations);

        // Measure deserialization
        var (deserializeTime, deserializeMemory) = await TimeOperationAsync(() =>
        {
            EAutomationEntity fromBytes = EAutomationEntity.FromBytes(serialized);
            return fromBytes.AttributeBytes.Length + fromBytes.AttributeLanguage.Length + fromBytes.AttributeString.Length;
        }, iterations);

        // Print performance results
        PrintPerformance(iterations, serializeTime, deserializeTime, serializeMemory, deserializeMemory);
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

        // Recap for single operation
        Console.WriteLine("\nRecap for Single Operation:");
        Console.WriteLine("- Serialization:");
        Console.WriteLine($"  Time: {serializeTime / iterations:F9} sec | {serializeTime / iterations:E1} sec");
        Console.WriteLine($"  Memory: {serializeMemory / iterations} bytes");
        Console.WriteLine("- Deserialization:");
        Console.WriteLine($"  Time: {deserializeTime / iterations:F9} sec | {deserializeTime / iterations:E1} sec");
        Console.WriteLine($"  Memory: {deserializeMemory / iterations} bytes");
        Console.WriteLine("- Combined:");
        Console.WriteLine($"  Time: {(serializeTime + deserializeTime) / iterations:F9} sec | {(serializeTime + deserializeTime) / iterations:E1} sec");
        Console.WriteLine($"  Memory: {(serializeMemory + deserializeMemory) / iterations} bytes");
    }
}