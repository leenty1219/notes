---
title: "phoneNumberCheckingResult(range:phoneNumber:)"
path: /documentation/foundation/nstextcheckingresult/phonenumbercheckingresult(range:phonenumber:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/phonenumbercheckingresult(range:phonenumber:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# phoneNumberCheckingResult(range:phoneNumber:)

*Type Method*

Creates and returns a text checking result with the specified phone number.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func phoneNumberCheckingResult(range: NSRange, phoneNumber: String) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `phoneNumber`: The phone number.

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`phoneNumber`](checkingtype/phonenumber.md).

## See Also

### Text Checking Results for Phone Numbers

- [`phoneNumber`](phonenumber.md) — The phone number of a type checking result.
