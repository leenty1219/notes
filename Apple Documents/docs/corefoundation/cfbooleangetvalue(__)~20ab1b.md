---
title: "CFBooleanGetValue(_:)"
path: /documentation/corefoundation/cfbooleangetvalue(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbooleangetvalue(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBooleanGetValue(_:)

*Function*

Returns the value of a CFBoolean object as a standard C type `Boolean`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBooleanGetValue(_ boolean: CFBoolean!) -> Bool
```

## Parameters

- `boolean`: The boolean to examine.

## Return Value

The value of `boolean`.

## See Also

### CFBoolean Miscellaneous Functions

- [`CFBooleanGetTypeID()`](cfbooleangettypeid().md) — Returns the Core Foundation type identifier for the CFBoolean opaque type.
