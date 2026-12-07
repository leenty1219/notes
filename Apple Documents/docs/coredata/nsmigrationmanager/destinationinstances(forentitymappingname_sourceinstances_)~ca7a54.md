---
title: "destinationInstances(forEntityMappingName:sourceInstances:)"
path: /documentation/coredata/nsmigrationmanager/destinationinstances(forentitymappingname:sourceinstances:)
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/destinationinstances(forentitymappingname:sourceinstances:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# destinationInstances(forEntityMappingName:sourceInstances:)

*Instance Method*

Returns the managed object instances created in the destination store for the named entity mapping for the given array of source instances.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func destinationInstances(forEntityMappingName mappingName: String, sourceInstances: [NSManagedObject]?) -> [NSManagedObject]
```

## Parameters

- `mappingName`: The name of an entity mapping in use.
- `sourceInstances`: A array of managed objects in the source store.

## Return Value

An array containing the managed object instances created in the destination store for the entity mapping named `mappingName` for `sourceInstances`. If `sourceInstances` is `nil`, all of the destination instances created by the specified property mapping are returned.

## Discussion

This method throws an `NSInvalidArgumentException` exception if `mappingName` is not a valid mapping name.

## See Also

### Managing Sources and Destinations

- [`associate(sourceInstance:withDestinationInstance:for:)`](associate(sourceinstance_withdestinationinstance_for_)~583954.md) — Associates a given source managed object instance with an array of destination instances for a given property mapping.
- [`sourceInstances(forEntityMappingName:destinationInstances:)`](sourceinstances(forentitymappingname_destinationinstances_)~7ccddc.md) — Returns the managed object instances in the source store used to create the given destination instances for the passed in property mapping.
