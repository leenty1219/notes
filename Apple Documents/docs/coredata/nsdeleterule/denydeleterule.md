---
title: "NSDeleteRule.denyDeleteRule"
path: /documentation/coredata/nsdeleterule/denydeleterule
url: https://developer.apple.com/documentation/coredata/nsdeleterule/denydeleterule
kind: case
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSDeleteRule.denyDeleteRule

*Case*

A rule that prevents the deletion of the owning managed object if the relationship has references to other objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case denyDeleteRule
```

## See Also

### Delete Rules

- [`NSDeleteRule.noActionDeleteRule`](noactiondeleterule.md) — A rule that prevents modification of the referenced managed objects.
- [`NSDeleteRule.nullifyDeleteRule`](nullifydeleterule.md) — A rule that nullifies the inverse relationship of the referenced managed objects.
- [`NSDeleteRule.cascadeDeleteRule`](cascadedeleterule.md) — A rule that deletes the referenced managed objects.
