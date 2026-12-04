---
title: "predicateForObjectsWithNoCorrelation()"
path: /documentation/healthkit/hkquery/predicateforobjectswithnocorrelation()
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjectswithnocorrelation()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForObjectsWithNoCorrelation()

*Type Method*

Returns a predicate that matches all objects that are not associated with a HealthKit correlation.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForObjectsWithNoCorrelation() -> NSPredicate
```

## Return Value

A predicate that matches all objects that are not associated with any HealthKit correlations.

## Discussion

Use this convenience method to create a predicate that matches all objects not associated with a [`HKCorrelation`](../hkcorrelation.md) object. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let noncorrelated = HKQuery.predicateForObjectsWithNoCorrelation()
 
let explicitNoncorrelated =
    NSPredicate(format: "%K == nil", HKPredicateKeyPathCorrelation)
```

**Objective-C**

```objc
NSPredicate *noncorrelated = [HKQuery predicateForObjectsWithNoCorrelation];
 
NSPredicate *explicitNoncorrelated =
[NSPredicate predicateWithFormat:@"%K == nil", HKPredicateKeyPathCorrelation];
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathCorrelation`](../hkpredicatekeypathcorrelation.md) — The key path for accessing the object’s correlation inside a predicate format string.
- [`HKCorrelation`](../hkcorrelation.md) — A sample that groups multiple related samples into a single entry.

### Creating object predicates

- [`predicateForObject(with:)`](predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(with:)`](predicateforobjects(with_)~2bd05b.md) — Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).
- [`predicateForObjects(from:)`](predicateforobjects(from_)-7j3p2~758742.md) — Returns a predicate that matches all the objects that were created by the provided source.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-89b4t~b9d998.md) — Returns a predicate that matches all the objects that were created by any of the provided sources.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(withDeviceProperty:allowedValues:)`](predicateforobjects(withdeviceproperty_allowedvalues_)~1cf1b7.md) — Returns a predicate that matches all objects created by devices with the specified properties.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-1ar4g~26f41f.md) — Returns a predicate that matches all the objects that were created by any of the provided source revisions.
- [`predicateForObjects(withMetadataKey:)`](predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
