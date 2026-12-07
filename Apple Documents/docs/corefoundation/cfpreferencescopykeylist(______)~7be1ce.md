---
title: "CFPreferencesCopyKeyList(_:_:_:)"
path: /documentation/corefoundation/cfpreferencescopykeylist(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencescopykeylist(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesCopyKeyList(_:_:_:)

*Function*

Constructs and returns the list of all keys set in the specified domain.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesCopyKeyList(_ applicationID: CFString, _ userName: CFString, _ hostName: CFString) -> CFArray?
```

## Parameters

- `applicationID`: The ID of the application whose preferences to search. Takes the form of a Java package name, `com.foosoft`.
- `userName`: [`kCFPreferencesCurrentUser`](kcfpreferencescurrentuser.md) to search the current-user domain, otherwise [`kCFPreferencesAnyUser`](kcfpreferencesanyuser.md) to search the any-user domain.
- `hostName`: [`kCFPreferencesCurrentHost`](kcfpreferencescurrenthost.md) to search the current-host domain, otherwise [`kCFPreferencesAnyHost`](kcfpreferencesanyhost.md) to search the any-host domain.

## Return Value

The list of keys. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting Preference Values

- [`CFPreferencesCopyAppValue(_:_:)`](cfpreferencescopyappvalue(____)~20fd2c.md) — Obtains a preference value for the specified key and application.
- [`CFPreferencesCopyMultiple(_:_:_:_:)`](cfpreferencescopymultiple(________)~1947fc.md) — Returns a dictionary containing preference values for multiple keys.
- [`CFPreferencesCopyValue(_:_:_:_:)`](cfpreferencescopyvalue(________)~bdce78.md) — Returns a preference value for a given domain.
- [`CFPreferencesGetAppBooleanValue(_:_:_:)`](cfpreferencesgetappbooleanvalue(______)~b6ad92.md) — Convenience function that directly obtains a Boolean preference value for the specified key.
- [`CFPreferencesGetAppIntegerValue(_:_:_:)`](cfpreferencesgetappintegervalue(______)~e5c3d5.md) — Convenience function that directly obtains an integer preference value for the specified key.
