---
title: "predicateForObjects(withMetadataKey:)"
path: /documentation/healthkit/hkquery/predicateforobjects(withmetadatakey:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(withmetadatakey:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForObjects(withMetadataKey:)

*Type Method*

Returns a predicate that matches any object whose metadata contains the provided key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForObjects(withMetadataKey key: String) -> NSPredicate
```

## Parameters

- `key`: The metadata key to match. For a list of preset keys, see Metadata Keys. You may also search for custom keys.

## Return Value

A predicate that matches any object whose metadata contains the provided key.

## Discussion

Use this convenience method to create a predicate that finds all objects with a specific key stored in their metadata. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let metadataKey = HKQuery.predicateForObjectsWithMetadataKey(HKMetadataKeyFoodType)
 
let explicitMetadataKey =
    NSPredicate(format: "%K.%K != nil",
                HKPredicateKeyPathMetadata, HKMetadataKeyFoodType)
```

**Objective-C**

```objc
NSPredicate *metadataKey =
    [HKQuery predicateForObjectsWithMetadataKey:HKMetadataKeyFoodType];
 
NSPredicate *explicitMetadataKey =
    [NSPredicate predicateWithFormat:@"%K.%K != nil",
     HKPredicateKeyPathMetadata,
     HKMetadataKeyFoodType];
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathMetadata`](../hkpredicatekeypathmetadata.md) — The key path for accessing the object’s metadata dictionary inside a predicate format string.
- [`metadata`](../hkobject/metadata.md) — The metadata for this HealthKit object.

### Creating object predicates

- [`predicateForObject(with:)`](predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(with:)`](predicateforobjects(with_)~2bd05b.md) — Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).
- [`predicateForObjects(from:)`](predicateforobjects(from_)-7j3p2~758742.md) — Returns a predicate that matches all the objects that were created by the provided source.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-89b4t~b9d998.md) — Returns a predicate that matches all the objects that were created by any of the provided sources.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(withDeviceProperty:allowedValues:)`](predicateforobjects(withdeviceproperty_allowedvalues_)~1cf1b7.md) — Returns a predicate that matches all objects created by devices with the specified properties.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-1ar4g~26f41f.md) — Returns a predicate that matches all the objects that were created by any of the provided source revisions.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.
