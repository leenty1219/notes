---
title: "CFStringConvertNSStringEncodingToEncoding(_:)"
path: /documentation/corefoundation/cfstringconvertnsstringencodingtoencoding(_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringconvertnsstringencodingtoencoding(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringConvertNSStringEncodingToEncoding(_:)

*Function*

Returns the Core Foundation encoding constant that is the closest mapping to a given Cocoa encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringConvertNSStringEncodingToEncoding(_ encoding: UInt) -> CFStringEncoding
```

## Parameters

- `encoding`: The Cocoa string encoding (of type [`NSStringEncoding`](../foundation/nsstringencoding.md)) to use.

## Return Value

The Core Foundation string encoding that is closest to the Cocoa string encoding `encoding`. Returns the [`kCFStringEncodingInvalidId`](kcfstringencodinginvalidid.md) constant if the mapping is not known.

## Discussion

The [`CFStringConvertEncodingToNSStringEncoding(_:)`](cfstringconvertencodingtonsstringencoding(__)~467bf8.md) function is complementary to this function.

## See Also

### Working With Encodings

- [`CFStringConvertEncodingToIANACharSetName(_:)`](cfstringconvertencodingtoianacharsetname(__)~f2f32d.md) — Returns the name of the IANA registry “charset” that is the closest mapping to a specified string encoding.
- [`CFStringConvertEncodingToNSStringEncoding(_:)`](cfstringconvertencodingtonsstringencoding(__)~467bf8.md) — Returns the Cocoa encoding constant that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertEncodingToWindowsCodepage(_:)`](cfstringconvertencodingtowindowscodepage(__)~0e9310.md) — Returns the Windows codepage identifier that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertIANACharSetNameToEncoding(_:)`](cfstringconvertianacharsetnametoencoding(__)~501d0c.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given IANA registry “charset” name.
- [`CFStringConvertWindowsCodepageToEncoding(_:)`](cfstringconvertwindowscodepagetoencoding(__)~1d3e43.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given Windows codepage identifier.
- [`CFStringGetFastestEncoding(_:)`](cfstringgetfastestencoding(__)~17ef58.md) — Returns for a CFString object the character encoding that requires the least conversion time.
- [`CFStringGetListOfAvailableEncodings()`](cfstringgetlistofavailableencodings().md) — Returns a pointer to a list of string encodings supported by the current system.
- [`CFStringGetMaximumSizeForEncoding(_:_:)`](cfstringgetmaximumsizeforencoding(____)~819204.md) — Returns the maximum number of bytes a string of a specified length (in Unicode characters) will take up if encoded in a specified encoding.
- [`CFStringGetMostCompatibleMacStringEncoding(_:)`](cfstringgetmostcompatiblemacstringencoding(__)~0a94a2.md) — Returns the most compatible Mac OS script value for the given input encoding.
- [`CFStringGetNameOfEncoding(_:)`](cfstringgetnameofencoding(__)~50b137.md) — Returns the canonical name of a specified string encoding.
- [`CFStringGetSmallestEncoding(_:)`](cfstringgetsmallestencoding(__)~5fbacd.md) — Returns the smallest encoding on the current system for the character contents of a string.
- [`CFStringGetSystemEncoding()`](cfstringgetsystemencoding().md) — Returns the default encoding used by the operating system when it creates strings.
- [`CFStringIsEncodingAvailable(_:)`](cfstringisencodingavailable(__)~a633a8.md) — Determines whether a given Core Foundation string encoding is available on the current system.
