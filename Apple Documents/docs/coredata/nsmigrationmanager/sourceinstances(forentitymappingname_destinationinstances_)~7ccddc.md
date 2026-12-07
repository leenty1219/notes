---
title: "sourceInstances(forEntityMappingName:destinationInstances:)"
path: /documentation/coredata/nsmigrationmanager/sourceinstances(forentitymappingname:destinationinstances:)
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/sourceinstances(forentitymappingname:destinationinstances:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sourceInstances(forEntityMappingName:destinationInstances:)

*Instance Method*

Returns the managed object instances in the source store used to create the given destination instances for the passed in property mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func sourceInstances(forEntityMappingName mappingName: String, destinationInstances: [NSManagedObject]?) -> [NSManagedObject]
```

## Parameters

- `mappingName`: The name of an entity mapping in use.
- `destinationInstances`: A array of managed objects in the destination store.

## Return Value

An array containing the managed object instances in the source store used to create `destinationInstances` using the entity mapping named `mappingName`. If `destinationInstances` is `nil`, all of the source instances used to create the destination instance for this property mapping are returned.

## Discussion

This method throws an `NSInvalidArgumentException` exception if `mappingName` is not a valid mapping name.

## See Also

### Managing Sources and Destinations

- [`associate(sourceInstance:withDestinationInstance:for:)`](associate(sourceinstance_withdestinationinstance_for_)~583954.md) — Associates a given source managed object instance with an array of destination instances for a given property mapping.
- [`destinationInstances(forEntityMappingName:sourceInstances:)`](destinationinstances(forentitymappingname_sourceinstances_)~ca7a54.md) — Returns the managed object instances created in the destination store for the named entity mapping for the given array of source instances.
