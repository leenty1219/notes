---
title: "CFPreferencesGetAppBooleanValue(_:_:_:)"
path: /documentation/corefoundation/cfpreferencesgetappbooleanvalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpreferencesgetappbooleanvalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFPreferencesGetAppBooleanValue(_:_:_:)

*Function*

Convenience function that directly obtains a Boolean preference value for the specified key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFPreferencesGetAppBooleanValue(_ key: CFString, _ applicationID: CFString, _ keyExistsAndHasValidFormat: UnsafeMutablePointer<DarwinBoolean>?) -> Bool
```

## Parameters

- `key`: The preference key whose value to obtain. The key must specify a preference whose value is of type `Boolean`.
- `applicationID`: The identifier of the application whose preferences are searched, typically [`kCFPreferencesCurrentApplication`](kcfpreferencescurrentapplication.md). Do not pass `NULL` or [`kCFPreferencesAnyApplication`](kcfpreferencesanyapplication.md). Takes the form of a Java package name, such as `com.foosoft`.
- `keyExistsAndHasValidFormat`: On return, `true` if the preference value for the specified key was located and found to be of type `Boolean`, otherwise `false`.

## Return Value

The preference data for the specified key and application, or if no value was located, `false`.

## See Also

### Getting Preference Values

- [`CFPreferencesCopyAppValue(_:_:)`](cfpreferencescopyappvalue(____)~20fd2c.md) — Obtains a preference value for the specified key and application.
- [`CFPreferencesCopyKeyList(_:_:_:)`](cfpreferencescopykeylist(______)~7be1ce.md) — Constructs and returns the list of all keys set in the specified domain.
- [`CFPreferencesCopyMultiple(_:_:_:_:)`](cfpreferencescopymultiple(________)~1947fc.md) — Returns a dictionary containing preference values for multiple keys.
- [`CFPreferencesCopyValue(_:_:_:_:)`](cfpreferencescopyvalue(________)~bdce78.md) — Returns a preference value for a given domain.
- [`CFPreferencesGetAppIntegerValue(_:_:_:)`](cfpreferencesgetappintegervalue(______)~e5c3d5.md) — Convenience function that directly obtains an integer preference value for the specified key.
