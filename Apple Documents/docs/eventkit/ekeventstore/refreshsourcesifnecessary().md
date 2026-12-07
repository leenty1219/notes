---
title: "refreshSourcesIfNecessary()"
path: /documentation/eventkit/ekeventstore/refreshsourcesifnecessary()
url: https://developer.apple.com/documentation/eventkit/ekeventstore/refreshsourcesifnecessary()
kind: method
module: EventKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+"
---

# refreshSourcesIfNecessary()

*Instance Method*

Pulls new data from remote sources, if necessary.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+

```swift
func refreshSourcesIfNecessary()
```

## Discussion

Use this method to pull new data from remote sources if the local data is out of date.

## See Also

### Saving and restoring state

- [`commit()`](commit().md) — Commits all unsaved changes to the event store.
- [`reset()`](reset().md) — Reverts the event store to its saved state.
