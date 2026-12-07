---
title: "CFDateFormatterSetProperty(_:_:_:)"
path: /documentation/corefoundation/cfdateformattersetproperty(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdateformattersetproperty(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterSetProperty(_:_:_:)

*Function*

Sets a date formatter property using a key-value pair.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDateFormatterSetProperty(_ formatter: CFDateFormatter!, _ key: CFString!, _ value: CFTypeRef!)
```

## Parameters

- `formatter`: The date formatter to modify.
- `key`: The name of the property to set. See [Date Formatter Property Keys](date-formatter-property-keys.md) for a description of possible values for this parameter.
- `value`: The value for `key`. This should be a CFType object corresponding to the specified key.

## See Also

### Configuring a Date Formatter

- [`CFDateFormatterSetFormat(_:_:)`](cfdateformattersetformat(____)~8df22f.md) — Sets the format string of the given date formatter to the specified value.
