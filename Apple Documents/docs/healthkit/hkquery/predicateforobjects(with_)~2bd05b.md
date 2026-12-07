---
title: "predicateForObjects(with:)"
path: /documentation/healthkit/hkquery/predicateforobjects(with:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForObjects(with:)

*Type Method*

Returns a predicate that matches the objects with the specified  universally unique identifiers (UUIDs).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForObjects(with UUIDs: Set<UUID>) -> NSPredicate
```

## Parameters

- `UUIDs`: The set of UUIDs to be matched.

## Return Value

A predicate that matches the specified objects based on their UUIDs.

## Discussion

HealthKit assigns a UUID to each object when it is saved to the HealthKit store. HealthKit uses these IDs to uniquely identify objects from the store. Use this convenience method to create a predicate that checks an object’s UUID against the provided set of UUIDs. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let uuids = HKQuery.predicateForObjectsWithUUIDs(myUUIDs)
 
let explicitUUIDs =
    NSPredicate(format: "%K IN %@", HKPredicateKeyPathUUID, myUUIDs)
```

**Objective-C**

```objc
NSPredicate *uuids = [HKQuery predicateForObjectsWithUUIDs:myUUIDs];
 
NSPredicate *explicitUUIDs = [NSPredicate predicateWithFormat:@"%K IN %@",
                              HKPredicateKeyPathUUID,
                              myUUIDs];
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathUUID`](../hkpredicatekeypathuuid.md) — The key path for accessing the object’s UUID inside a predicate format string.
- [`uuid`](../hkobject/uuid.md) — The universally unique identifier (UUID) for this HealthKit object.

### Creating object predicates

- [`predicateForObject(with:)`](predicateforobject(with_)~d7f930.md) — Returns a predicate that matches an object with the specified universally unique identifier (UUID).
- [`predicateForObjects(from:)`](predicateforobjects(from_)-7j3p2~758742.md) — Returns a predicate that matches all the objects that were created by the provided source.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-89b4t~b9d998.md) — Returns a predicate that matches all the objects that were created by any of the provided sources.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-9h87f~4dfea2.md) — Returns a predicate that matches all the objects that were created by any of the provided devices.
- [`predicateForObjects(withDeviceProperty:allowedValues:)`](predicateforobjects(withdeviceproperty_allowedvalues_)~1cf1b7.md) — Returns a predicate that matches all objects created by devices with the specified properties.
- [`predicateForObjects(from:)`](predicateforobjects(from_)-1ar4g~26f41f.md) — Returns a predicate that matches all the objects that were created by any of the provided source revisions.
- [`predicateForObjects(withMetadataKey:)`](predicateforobjects(withmetadatakey_)~50c536.md) — Returns a predicate that matches any object whose metadata contains the provided key.
- [`predicateForObjects(withMetadataKey:allowedValues:)`](predicateforobjects(withmetadatakey_allowedvalues_)~0e555e.md) — Returns a predicate that matches objects based on the provided metadata key and an array of target values.
- [`predicateForObjects(withMetadataKey:operatorType:value:)`](predicateforobjects(withmetadatakey_operatortype_value_)~768736.md) — Returns a predicate that matches objects based on the provided metadata key, value, and operator.
- [`predicateForObjectsWithNoCorrelation()`](predicateforobjectswithnocorrelation().md) — Returns a predicate that matches all objects that are not associated with a HealthKit correlation.
