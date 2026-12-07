---
title: "predicateForObjects(withMetadataKey:allowedValues:)"
path: /documentation/healthkit/hkquery/predicateforobjects(withmetadatakey:allowedvalues:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(withmetadatakey:allowedvalues:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForObjects(withMetadataKey:allowedValues:)

*Type Method*

Returns a predicate that matches objects based on the provided metadata key and an array of target values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForObjects(withMetadataKey key: String, allowedValues: [Any]) -> NSPredicate
```

## Parameters

- `key`: The metadata key for the value to be matched. For a list of preset keys, see Metadata Keys. You may also search using custom keys.
- `allowedValues`: An array of valid values. These values must be [`NSString`](../../foundation/nsstring.md), [`NSNumber`](../../foundation/nsnumber.md), or [`NSDate`](../../foundation/nsdate.md) instances.

## Return Value

A predicate that matches objects based on the provided metadata key and an array of target values..

## Discussion

Use this convenience method to create a predicate that matches objects based on their metadata. When this predicate is evaluated, it gets the metadata’s value for the provided key. Then the predicate checks that value against the `allowedValues` array. If the array contains a matching value, the predicate returns [`true`](../../swift/true.md); otherwise, it returns [`false`](../../swift/false.md).

The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let metadataValues =
    HKQuery.predicateForObjectsWithMetadataKey(HKMetadataKeyFoodType,
                                               allowedValues: ["Pizza", "Tofu"])
 
 
let explicitMetadataKey = NSPredicate(format: "%K.%K IN %@",
                                      HKPredicateKeyPathMetadata, HKMetadataKeyFoodType, ["Pizza", "Tofu"])
```

**Objective-C**

```objc
NSPredicate *metadataValues =
    [HKQuery predicateForObjectsWithMetadataKey:HKMetadataKeyFoodType
                                  allowedValues:@[@"Pizza", @"Tofu"]];
 
NSPredicate *explicitMetadataValues =
    [NSPredicate predicateWithFormat:@"%K.%K in %@",
     HKPredicateKeyPathMetadata,
     HKMetadataKeyFoodType,
     @[@"Pizza", @"Tofu"]];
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
- [`predicateForObjects(withMetadataKey:)`](predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.
