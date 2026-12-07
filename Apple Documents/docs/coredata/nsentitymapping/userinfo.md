---
title: "userInfo"
path: /documentation/coredata/nsentitymapping/userinfo
url: https://developer.apple.com/documentation/coredata/nsentitymapping/userinfo
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

The user info dictionary for the entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: [AnyHashable : Any]? { get set }
```

## Discussion

You can use the info dictionary in any way that might be useful in your migration. You can set the contents of the dictionary directory or using the appropriate inspector in the Xcode mapping model editor.

## See Also

### Managing Mapping Information

- [`name`](name.md) — The name of the entity mapping.
- [`mappingType`](mappingtype.md) — The mapping type for the entity mapping.
- [`entityMigrationPolicyClassName`](entitymigrationpolicyclassname.md) — The class name of the migration policy for the entity mapping.
- [`attributeMappings`](attributemappings.md) — The array of attribute mappings for the entity mapping.
- [`relationshipMappings`](relationshipmappings.md) — The array of relationship mappings for the entity mapping.
