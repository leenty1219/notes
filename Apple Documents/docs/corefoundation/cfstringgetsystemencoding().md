---
title: "CFStringGetSystemEncoding()"
path: /documentation/corefoundation/cfstringgetsystemencoding()
url: https://developer.apple.com/documentation/corefoundation/cfstringgetsystemencoding()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetSystemEncoding()

*Function*

Returns the default encoding used by the operating system when it creates strings.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetSystemEncoding() -> CFStringEncoding
```

## Return Value

The default string encoding.

## Discussion

This function returns the default text encoding used by the OS when it creates strings. In macOS, this encoding is determined by the user’s preferred language setting. The preferred language is the first language listed in the International pane of the System Preferences.

In most situations you will not want to use this function, however, because your primary interest will be your application’s default text encoding. The application encoding is required when you create a CFStringRef from strings stored in Resource Manager resources, which typically use one of the Mac encodings such as MacRoman or MacJapanese.

To get your application’s default text encoding, call the `GetApplicationTextEncoding` Carbon function.

## See Also

### Working With Encodings

- [`CFStringConvertEncodingToIANACharSetName(_:)`](cfstringconvertencodingtoianacharsetname(__)~f2f32d.md) — Returns the name of the IANA registry “charset” that is the closest mapping to a specified string encoding.
- [`CFStringConvertEncodingToNSStringEncoding(_:)`](cfstringconvertencodingtonsstringencoding(__)~467bf8.md) — Returns the Cocoa encoding constant that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertEncodingToWindowsCodepage(_:)`](cfstringconvertencodingtowindowscodepage(__)~0e9310.md) — Returns the Windows codepage identifier that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertIANACharSetNameToEncoding(_:)`](cfstringconvertianacharsetnametoencoding(__)~501d0c.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given IANA registry “charset” name.
- [`CFStringConvertNSStringEncodingToEncoding(_:)`](cfstringconvertnsstringencodingtoencoding(__)~d9b6cc.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given Cocoa encoding.
- [`CFStringConvertWindowsCodepageToEncoding(_:)`](cfstringconvertwindowscodepagetoencoding(__)~1d3e43.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given Windows codepage identifier.
- [`CFStringGetFastestEncoding(_:)`](cfstringgetfastestencoding(__)~17ef58.md) — Returns for a CFString object the character encoding that requires the least conversion time.
- [`CFStringGetListOfAvailableEncodings()`](cfstringgetlistofavailableencodings().md) — Returns a pointer to a list of string encodings supported by the current system.
- [`CFStringGetMaximumSizeForEncoding(_:_:)`](cfstringgetmaximumsizeforencoding(____)~819204.md) — Returns the maximum number of bytes a string of a specified length (in Unicode characters) will take up if encoded in a specified encoding.
- [`CFStringGetMostCompatibleMacStringEncoding(_:)`](cfstringgetmostcompatiblemacstringencoding(__)~0a94a2.md) — Returns the most compatible Mac OS script value for the given input encoding.
- [`CFStringGetNameOfEncoding(_:)`](cfstringgetnameofencoding(__)~50b137.md) — Returns the canonical name of a specified string encoding.
- [`CFStringGetSmallestEncoding(_:)`](cfstringgetsmallestencoding(__)~5fbacd.md) — Returns the smallest encoding on the current system for the character contents of a string.
- [`CFStringIsEncodingAvailable(_:)`](cfstringisencodingavailable(__)~a633a8.md) — Determines whether a given Core Foundation string encoding is available on the current system.
