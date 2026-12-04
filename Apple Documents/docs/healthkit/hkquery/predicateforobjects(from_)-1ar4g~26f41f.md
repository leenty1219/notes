---
title: "predicateForObjects(from:)"
path: /documentation/healthkit/hkquery/predicateforobjects(from:)-1ar4g
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(from:)-1ar4g
kind: method
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# predicateForObjects(from:)

*Type Method*

Returns a predicate that matches all the objects that were created by any of the provided source revisions.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func predicateForObjects(from sourceRevisions: Set<HKSourceRevision>) -> NSPredicate
```

## Parameters

- `sourceRevisions`: A set of source revisions that have saved data to the HealthKit store.

## Return Value

A predicate that matches all the objects created by any of the provided source revisions.

## Discussion

The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let fromSourceRevisions = HKQuery.predicateForObjectsFromSourceRevisions(sourceRevisions)
 
let explicitFromSourceRevisions = NSPredicate(format: "%K IN %@", HKPredicateKeyPathSourceRevision, sourceRevisions)
```

**Objective-C**

```objc
NSPredicate *fromSourceRevisions = [HKQuery predicateForObjectsFromSourceRevisions:sourceRevisions];
 
NSPredicate *explicitFromSourceRevisions = [NSPredicate predicateWithFormat:@"%K IN %@",
                                            HKPredicateKeyPathSourceRevision,
                                            sourceRevisions];
```

## See Also

### Creating object predicates

- [`predicateForObject(with:)`](predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(with:)`](predicateforobjects(with_)~2bd05b.md) — Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).
- [`predicateForObjects(from:)`](predicateforobjects(from_)-7j3p2~758742.md) — Returns a predicate that matches all the objects that were created by the provided source.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-89b4t~b9d998.md) — Returns a predicate that matches all the objects that were created by any of the provided sources.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(withDeviceProperty:allowedValues:)`](predicateforobjects(withdeviceproperty_allowedvalues_)~1cf1b7.md) — Returns a predicate that matches all objects created by devices with the specified properties.
- [`predicateForObjects(withMetadataKey:)`](predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.
