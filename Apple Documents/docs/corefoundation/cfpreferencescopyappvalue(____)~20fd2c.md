---
title: "CFPreferencesCopyAppValue(_:_:)"
path: /documentation/corefoundation/cfpreferencescopyappvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencescopyappvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesCopyAppValue(_:_:)

*Function*

Obtains a preference value for the specified key and application.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesCopyAppValue(_ key: CFString, _ applicationID: CFString) -> CFPropertyList?
```

## Parameters

- `key`: The preference key whose value to obtain.
- `applicationID`: The identifier of the application whose preferences to search, typically [`kCFPreferencesCurrentApplication`](kcfpreferencescurrentapplication.md). Do not pass `NULL` or [`kCFPreferencesAnyApplication`](kcfpreferencesanyapplication.md). Takes the form of a Java package name, `com.foosoft`.

## Return Value

The preference data for the specified key and application. If no value was located, returns `NULL`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

Note that values returned from this function are immutable, even if you have recently set the value using a mutable object.

## See Also

### Getting Preference Values

- [`CFPreferencesCopyKeyList(_:_:_:)`](cfpreferencescopykeylist(______)~7be1ce.md) — Constructs and returns the list of all keys set in the specified domain.
- [`CFPreferencesCopyMultiple(_:_:_:_:)`](cfpreferencescopymultiple(________)~1947fc.md) — Returns a dictionary containing preference values for multiple keys.
- [`CFPreferencesCopyValue(_:_:_:_:)`](cfpreferencescopyvalue(________)~bdce78.md) — Returns a preference value for a given domain.
- [`CFPreferencesGetAppBooleanValue(_:_:_:)`](cfpreferencesgetappbooleanvalue(______)~b6ad92.md) — Convenience function that directly obtains a Boolean preference value for the specified key.
- [`CFPreferencesGetAppIntegerValue(_:_:_:)`](cfpreferencesgetappintegervalue(______)~e5c3d5.md) — Convenience function that directly obtains an integer preference value for the specified key.
