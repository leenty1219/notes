---
title: "predicateForObjects(from:)"
path: /documentation/healthkit/hkquery/predicateforobjects(from:)-7j3p2
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(from:)-7j3p2
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForObjects(from:)

*Type Method*

Returns a predicate that matches all the objects that were created by the provided source.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForObjects(from source: HKSource) -> NSPredicate
```

## Parameters

- `source`: The source that saved data into the HealthKit store. The source object represents either an app or a devices capable of saving data directly into the HealthKit store (for example, a linked Bluetooth heart rate monitor).

## Return Value

A predicate that matches all the objects created by the provided source.

## Discussion

Use this convenience method to create a predicate that finds all the objects from a specific app or device. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let fromSource = HKQuery.predicateForObjectsFromSource(source)
 
let explicitFromSource =
    NSPredicate(format: "%K == %@", HKPredicateKeyPathSource, source)
```

**Objective-C**

```objc
NSPredicate *fromSource = [HKQuery predicateForObjectsFromSource:source];
 
NSPredicate *explicitFromSource = [NSPredicate predicateWithFormat:@"%K == %@",
                                   HKPredicateKeyPathSource,
                                   source];
```

## See Also

### Related Documentation

- [`source`](../hkobject/source.md) — A HealthKit source, representing the app or device that created this object. *(deprecated)*
- [`HKSourceQuery`](../hksourcequery.md) — A query that returns a list of sources, such as apps and devices, that have saved matching queries to the HealthKit store.

### Creating object predicates

- [`predicateForObject(with:)`](predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(with:)`](predicateforobjects(with_)~2bd05b.md) — Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).
- [`predicateForObjects(from:)`](predicateforobjects(from_)-89b4t~b9d998.md) — Returns a predicate that matches all the objects that were created by any of the provided sources.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(withDeviceProperty:allowedValues:)`](predicateforobjects(withdeviceproperty_allowedvalues_)~1cf1b7.md) — Returns a predicate that matches all objects created by devices with the specified properties.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-1ar4g~26f41f.md) — Returns a predicate that matches all the objects that were created by any of the provided source revisions.
- [`predicateForObjects(withMetadataKey:)`](predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.
