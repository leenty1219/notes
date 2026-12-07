---
title: "name"
path: /documentation/coredata/nsentitymapping/name
url: https://developer.apple.com/documentation/coredata/nsentitymapping/name
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# name

*Instance Property*

The name of the entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var name: String! { get set }
```

## Discussion

The name is used only as a means of distinguishing mappings in a model. If not specified, the value defaults to SOURCE->DESTINATION.

## See Also

### Managing Mapping Information

- [`mappingType`](mappingtype.md) — The mapping type for the entity mapping.
- [`entityMigrationPolicyClassName`](entitymigrationpolicyclassname.md) — The class name of the migration policy for the entity mapping.
- [`attributeMappings`](attributemappings.md) — The array of attribute mappings for the entity mapping.
- [`relationshipMappings`](relationshipmappings.md) — The array of relationship mappings for the entity mapping.
- [`userInfo`](userinfo.md) — The user info dictionary for the entity mapping.
