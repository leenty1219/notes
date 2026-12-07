---
title: "removeObject(forKey:)"
path: /documentation/foundation/nsubiquitouskeyvaluestore/removeobject(forkey:)
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/removeobject(forkey:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# removeObject(forKey:)

*Instance Method*

Removes the value for the specified key from the iCloud key-value store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
func removeObject(forKey aKey: String)
```

## Parameters

- `aKey`: The key with the value you want to remove.

## Discussion

This method removes the specified key and value from the in-memory version of the store’s data. The next time the system synchronizes the data, it removes the key from the on-disk storage and iCloud server. If the key is not in the key-value store, this method does nothing.
