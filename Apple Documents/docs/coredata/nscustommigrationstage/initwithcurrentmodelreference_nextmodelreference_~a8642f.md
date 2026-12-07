---
title: "initWithCurrentModelReference:nextModelReference:"
path: /documentation/coredata/nscustommigrationstage/initwithcurrentmodelreference:nextmodelreference:
url: https://developer.apple.com/documentation/coredata/nscustommigrationstage/initwithcurrentmodelreference:nextmodelreference:
kind: method
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# initWithCurrentModelReference:nextModelReference:

*Instance Method*

Creates a custom migration stage with the specified source and destination model references.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (instancetype) initWithCurrentModelReference:(NSManagedObjectModelReference *) currentModel nextModelReference:(NSManagedObjectModelReference *) nextModel;
```

## Parameters

- `currentModel`: The reference that represents the migration’s source model.
- `nextModel`: The reference that represents the migration’s destination model.

## Return Value

An initialized custom migration stage, or `nil` if Core Data can’t create one.

## See Also

### Creating a custom migration stage

- [`NSManagedObjectModelReference`](../nsmanagedobjectmodelreference.md) — An object that describes a specific version of an object model.
