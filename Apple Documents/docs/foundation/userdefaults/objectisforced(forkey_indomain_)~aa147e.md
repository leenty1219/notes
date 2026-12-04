---
title: "objectIsForced(forKey:inDomain:)"
path: /documentation/foundation/userdefaults/objectisforced(forkey:indomain:)
url: https://developer.apple.com/documentation/foundation/userdefaults/objectisforced(forkey:indomain:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objectIsForced(forKey:inDomain:)

*Instance Method*

Returns a Boolean value that indicates whether an administrator provided the value for the key in the specified domain.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objectIsForced(forKey key: String, inDomain domain: String) -> Bool
```

## Parameters

- `key`: The name of the key to check.
- `domain`: The domain that contains the key.

## Return Value

`true` if an administrator provides a value for the key, otherwise `false`.

## Discussion

Apps can’t change the value of managed keys, so use this method to determine if you can make changes to a key in a specific domain. For example, you might use this method to check for overrides of settings belonging to a shared app group. If a key is managed, disable any app-specific UI you use to change the value of that key.

## See Also

### Checking for managed keys

- [`objectIsForced(forKey:)`](objectisforced(forkey_)~94a17f.md) — Returns a Boolean value that indicates whether an administrator provided the value for the specified key.
