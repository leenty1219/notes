---
title: "CFStringGetListOfAvailableEncodings()"
path: /documentation/corefoundation/cfstringgetlistofavailableencodings()
url: https://developer.apple.com/documentation/corefoundation/cfstringgetlistofavailableencodings()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetListOfAvailableEncodings()

*Function*

Returns a pointer to a list of string encodings supported by the current system.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetListOfAvailableEncodings() -> UnsafePointer<CFStringEncoding>!
```

## Return Value

A pointer to a [`kCFStringEncodingInvalidId`](kcfstringencodinginvalidid.md)-terminated list of `enum` constants, each of type [`CFStringEncoding`](cfstringencoding.md).

## See Also

### Working With Encodings

- [`CFStringConvertEncodingToIANACharSetName(_:)`](cfstringconvertencodingtoianacharsetname(__)~f2f32d.md) — Returns the name of the IANA registry “charset” that is the closest mapping to a specified string encoding.
- [`CFStringConvertEncodingToNSStringEncoding(_:)`](cfstringconvertencodingtonsstringencoding(__)~467bf8.md) — Returns the Cocoa encoding constant that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertEncodingToWindowsCodepage(_:)`](cfstringconvertencodingtowindowscodepage(__)~0e9310.md) — Returns the Windows codepage identifier that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertIANACharSetNameToEncoding(_:)`](cfstringconvertianacharsetnametoencoding(__)~501d0c.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given IANA registry “charset” name.
- [`CFStringConvertNSStringEncodingToEncoding(_:)`](cfstringconvertnsstringencodingtoencoding(__)~d9b6cc.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given Cocoa encoding.
- [`CFStringConvertWindowsCodepageToEncoding(_:)`](cfstringconvertwindowscodepagetoencoding(__)~1d3e43.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given Windows codepage identifier.
- [`CFStringGetFastestEncoding(_:)`](cfstringgetfastestencoding(__)~17ef58.md) — Returns for a CFString object the character encoding that requires the least conversion time.
- [`CFStringGetMaximumSizeForEncoding(_:_:)`](cfstringgetmaximumsizeforencoding(____)~819204.md) — Returns the maximum number of bytes a string of a specified length (in Unicode characters) will take up if encoded in a specified encoding.
- [`CFStringGetMostCompatibleMacStringEncoding(_:)`](cfstringgetmostcompatiblemacstringencoding(__)~0a94a2.md) — Returns the most compatible Mac OS script value for the given input encoding.
- [`CFStringGetNameOfEncoding(_:)`](cfstringgetnameofencoding(__)~50b137.md) — Returns the canonical name of a specified string encoding.
- [`CFStringGetSmallestEncoding(_:)`](cfstringgetsmallestencoding(__)~5fbacd.md) — Returns the smallest encoding on the current system for the character contents of a string.
- [`CFStringGetSystemEncoding()`](cfstringgetsystemencoding().md) — Returns the default encoding used by the operating system when it creates strings.
- [`CFStringIsEncodingAvailable(_:)`](cfstringisencodingavailable(__)~a633a8.md) — Determines whether a given Core Foundation string encoding is available on the current system.
