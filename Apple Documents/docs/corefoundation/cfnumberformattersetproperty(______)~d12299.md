---
title: "CFNumberFormatterSetProperty(_:_:_:)"
path: /documentation/corefoundation/cfnumberformattersetproperty(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberformattersetproperty(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberFormatterSetProperty(_:_:_:)

*Function*

Sets a number formatter property using a key-value pair.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberFormatterSetProperty(_ formatter: CFNumberFormatter!, _ key: CFNumberFormatterKey!, _ value: CFTypeRef!)
```

## Parameters

- `formatter`: The number formatter to modify.
- `key`: The name of the property of `formatter` to set. See [Number Formatter Property Keys](number-formatter-property-keys.md) for a description of possible values.
- `value`: The value of the specified key. This must be an instance of the correct `CFType` object for the corresponding key.

## See Also

### Configuring a Number Formatter

- [`CFNumberFormatterSetFormat(_:_:)`](cfnumberformattersetformat(____)~f50e00.md) — Sets the format string of a number formatter.
