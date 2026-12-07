---
title: "HKElectrocardiogram"
path: /documentation/healthkit/hkelectrocardiogram
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogram
kind: class
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKElectrocardiogram

*Class*

A sample for electrocardiogram data.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
class HKElectrocardiogram
```

## Overview

An [`HKElectrocardiogram`](hkelectrocardiogram.md) is a collection of voltage values representing waveforms from one or more leads. The [`HKElectrocardiogram`](hkelectrocardiogram.md) sample provides high-level details about the ECG reading, such as the sampling frequency or classification. HealthKit provides read-only access to electrocardiogram (ECG) data saved by Apple Watch.

You can query for [`HKElectrocardiogram`](hkelectrocardiogram.md) samples using an [`HKSampleQuery`](hksamplequery.md).

```swift
// Create the electrocardiogram sample type.
let ecgType = HKObjectType.electrocardiogramType()


// Query for electrocardiogram samples
let ecgQuery = HKSampleQuery(sampleType: ecgType,
                             predicate: nil,
                             limit: HKObjectQueryNoLimit,
                             sortDescriptors: nil) { (query, samples, error) in
    if let error = error {
        // Handle the error here.
        fatalError("*** An error occurred \(error.localizedDescription) ***")
    }
    
    guard let ecgSamples = samples as? [HKElectrocardiogram] else {
        fatalError("*** Unable to convert \(String(describing: samples)) to [HKElectrocardiogram] ***")
    }
    
    for sample in ecgSamples {
        // Handle the samples here.
        
    }
}

// Execute the query.
healthStore.execute(ecgQuery)
```

After retrieving an [`HKElectrocardiogram`](hkelectrocardiogram.md) sample, you can access the voltage measurements associated with the sample use an [`HKElectrocardiogramQuery`](hkelectrocardiogramquery.md) query.

```swift
// Create a query for the voltage measurements
let voltageQuery = HKElectrocardiogramQuery(ecgSample) { (query, result) in
    switch(result) {
    
    case .measurement(let measurement):
        if let voltageQuantity = measurement.quantity(for: .appleWatchSimilarToLeadI) {
            // Do something with the voltage quantity here.

        }
    
    case .done:
        // No more voltage measurements. Finish processing the existing measurements.

    case .error(let error):
        // Handle the error here.

    }
}

// Execute the query.
healthStore.execute(voltageQuery)
```

## Topics

### Accessing Overview Information

- [`classification`](hkelectrocardiogram/classification-swift.property.md) — The ECG’s classification.
- [`HKElectrocardiogram.Classification`](hkelectrocardiogram/classification-swift.enum.md) — Classifications returned by Apple Watch’s ECG algorithm.
- [`averageHeartRate`](hkelectrocardiogram/averageheartrate.md) — The user’s average heart rate during the ECG.
- [`symptomsStatus`](hkelectrocardiogram/symptomsstatus-swift.property.md) — A value that indicates whether the user entered a symptom when they recorded the ECG.
- [`HKElectrocardiogram.SymptomsStatus`](hkelectrocardiogram/symptomsstatus-swift.enum.md) — Values indicating whether the user entered a symptom when they recorded the ECG.

### Accessing Voltage Measurements

- [`numberOfVoltageMeasurements`](hkelectrocardiogram/numberofvoltagemeasurements.md) — The number of voltage measurements associated with this sample.
- [`samplingFrequency`](hkelectrocardiogram/samplingfrequency.md) — The frequency at which the Apple Watch sampled the voltage.
- [`HKElectrocardiogram.VoltageMeasurement`](hkelectrocardiogram/voltagemeasurement.md) — The voltage for all leads at a single point in time.
- [`HKElectrocardiogram.Lead`](hkelectrocardiogram/lead.md) — The lead used to record a voltage measurement.

### Specifying Metadata

- [`HKMetadataKeyAppleECGAlgorithmVersion`](hkmetadatakeyappleecgalgorithmversion.md) — A key for metadata indicating the version number of the algorithm Apple Watch uses to generate an ECG reading.
- [`HKAppleECGAlgorithmVersion`](hkappleecgalgorithmversion.md) — Version numbers for the algorithm Apple Watch uses to generate an ECG reading.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathECGClassification`](hkpredicatekeypathecgclassification.md) — The key path for the sample’s classification.
- [`HKPredicateKeyPathECGSymptomsStatus`](hkpredicatekeypathecgsymptomsstatus.md) — The key path for the sample’s symptom status.
- [`HKPredicateKeyPathAverageHeartRate`](hkpredicatekeypathaverageheartrate.md) — The key path for the sample’s average heart rate.

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Electrocardiograms

- [`HKElectrocardiogram.VoltageMeasurement`](hkelectrocardiogram/voltagemeasurement.md) — The voltage for all leads at a single point in time.
