---
title: "CFPreferencesCopyApplicationList(_:_:)"
path: /documentation/corefoundation/cfpreferencescopyapplicationlist(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencescopyapplicationlist(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFPreferencesCopyApplicationList(_:_:)

*Function*

Constructs and returns the list of all applications that have preferences in the scope of the specified user and host.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFPreferencesCopyApplicationList(_ userName: CFString, _ hostName: CFString) -> CFArray?
```

## Parameters

- `userName`: [`kCFPreferencesCurrentUser`](kcfpreferencescurrentuser.md) to search the current-user domain, otherwise [`kCFPreferencesAnyUser`](kcfpreferencesanyuser.md) to search the any-user domain.
- `hostName`: [`kCFPreferencesCurrentHost`](kcfpreferencescurrenthost.md) to search the current-host domain, otherwise [`kCFPreferencesAnyHost`](kcfpreferencesanyhost.md) to search the any-host domain.

## Return Value

The list of application IDs. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Miscellaneous Functions

- [`CFPreferencesAppValueIsForced(_:_:)`](cfpreferencesappvalueisforced(____)~f836c8.md) — Determines whether or not a given key has been imposed on the user.
