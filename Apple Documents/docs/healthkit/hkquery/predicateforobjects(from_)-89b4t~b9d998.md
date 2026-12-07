---
title: "predicateForObjects(from:)"
path: /documentation/healthkit/hkquery/predicateforobjects(from:)-89b4t
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(from:)-89b4t
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForObjects(from:)

*Type Method*

Returns a predicate that matches all the objects that were created by any of the provided sources.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForObjects(from sources: Set<HKSource>) -> NSPredicate
```

## Parameters

- `sources`: A set of sources that have saved data to the HealthKit store.

## Return Value

A predicate that matches all the objects created by any of the provided sources.

## Discussion

Use this convenience method to create a predicate that finds all the objects from a specified set of apps or devices. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let fromSources = HKQuery.predicateForObjectsFromSources(sources)
 
let explicitFromSources =
    NSPredicate(format: "%K IN %@", HKPredicateKeyPathSource, sources)
```

**Objective-C**

```objc
NSPredicate *fromSources = [HKQuery predicateForObjectsFromSources:sources];
 
NSPredicate *explicitFromSources = [NSPredicate predicateWithFormat:@"%K IN %@",
                                   HKPredicateKeyPathSource,
                                   sources];
```

## See Also

### Related Documentation

- [`source`](../hkobject/source.md) — A HealthKit source, representing the app or device that created this object. *(deprecated)*
- [`HKSourceQuery`](../hksourcequery.md) — A query that returns a list of sources, such as apps and devices, that have saved matching queries to the HealthKit store.

### Creating object predicates

- [`predicateForObject(with:)`](predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(with:)`](predicateforobjects(with_)~2bd05b.md) — Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).
- [`predicateForObjects(from:)`](predicateforobjects(from_)-7j3p2~758742.md) — Returns a predicate that matches all the objects that were created by the provided source.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(withDeviceProperty:allowedValues:)`](predicateforobjects(withdeviceproperty_allowedvalues_)~1cf1b7.md) — Returns a predicate that matches all objects created by devices with the specified properties.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-1ar4g~26f41f.md) — Returns a predicate that matches all the objects that were created by any of the provided source revisions.
- [`predicateForObjects(withMetadataKey:)`](predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.
