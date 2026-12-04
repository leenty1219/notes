---
title: "CFPreferencesCopyMultiple(_:_:_:_:)"
path: /documentation/corefoundation/cfpreferencescopymultiple(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencescopymultiple(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesCopyMultiple(_:_:_:_:)

*Function*

Returns a dictionary containing preference values for multiple keys.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesCopyMultiple(_ keysToFetch: CFArray?, _ applicationID: CFString, _ userName: CFString, _ hostName: CFString) -> CFDictionary
```

## Parameters

- `keysToFetch`: An array of preference keys the values of which to obtain.
- `applicationID`: The ID of the application whose preferences are searched. Takes the form of a Java package name, such as `com.foosoft`.
- `userName`: [`kCFPreferencesCurrentUser`](kcfpreferencescurrentuser.md) to search the current-user domain, otherwise [`kCFPreferencesAnyUser`](kcfpreferencesanyuser.md) to search the any-user domain.
- `hostName`: [`kCFPreferencesCurrentHost`](kcfpreferencescurrenthost.md) to search the current-host domain, otherwise [`kCFPreferencesAnyHost`](kcfpreferencesanyhost.md) to search the any-host domain.

## Return Value

A dictionary containing the preference values for the keys specified by `keysToFetch` for the specified domain. If no values were located, returns an empty dictionary. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Note that values returned from this function are immutable, even if you have recently set the value using a mutable object.

## See Also

### Getting Preference Values

- [`CFPreferencesCopyAppValue(_:_:)`](cfpreferencescopyappvalue(____)~20fd2c.md) — Obtains a preference value for the specified key and application.
- [`CFPreferencesCopyKeyList(_:_:_:)`](cfpreferencescopykeylist(______)~7be1ce.md) — Constructs and returns the list of all keys set in the specified domain.
- [`CFPreferencesCopyValue(_:_:_:_:)`](cfpreferencescopyvalue(________)~bdce78.md) — Returns a preference value for a given domain.
- [`CFPreferencesGetAppBooleanValue(_:_:_:)`](cfpreferencesgetappbooleanvalue(______)~b6ad92.md) — Convenience function that directly obtains a Boolean preference value for the specified key.
- [`CFPreferencesGetAppIntegerValue(_:_:_:)`](cfpreferencesgetappintegervalue(______)~e5c3d5.md) — Convenience function that directly obtains an integer preference value for the specified key.
