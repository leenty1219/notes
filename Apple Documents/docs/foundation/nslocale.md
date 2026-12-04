---
title: "NSLocale"
path: /documentation/foundation/nslocale
url: https://developer.apple.com/documentation/foundation/nslocale
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLocale

*Class*

Information about linguistic, cultural, and technological conventions for use in formatting data for presentation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSLocale
```

## Overview

In Swift, this object bridges to [`Locale`](locale.md); use [`NSLocale`](nslocale.md) when you need reference semantics or other Foundation-specific behavior.

You typically use a locale to format and interpret information about and according to the user’s customs and preferences.

You can initialize any number of locale instances with [`init(localeIdentifier:)`](nslocale/init(localeidentifier_)~e2a442.md) using one of the locale identifiers found in the [`availableLocaleIdentifiers`](nslocale/availablelocaleidentifiers.md) array. However, you usually use a locale configured to match the preferences of the current user.

Use the [`current`](nslocale/current.md) property to get the locale matching the current user’s preferences. If you need to be alerted when the user does make changes to region settings, register for the [`currentLocaleDidChangeNotification`](nslocale/currentlocaledidchangenotification.md) notification. Alternatively, you can use the [`autoupdatingCurrent`](nslocale/autoupdatingcurrent.md) property to get a locale that automatically updates with the user’s configuration settings:

**Swift**

```swift
let locale = NSLocale.autoupdatingCurrent
```

**Objective-C**

```objc
NSLocale* locale = [NSLocale autoupdatingCurrentLocale];
```

You can inspect a locale by reading its properties, as listed in Getting Information About a Locale. For properties containing a code or identifier, you can then obtain a string suitable for presentation to the user with the methods listed in Getting Display Information About a Locale. For example, you can report the user’s language as a string localized in that language using the autoupdating locale obtained in the previous example:

**Swift**

```swift
let code = locale.languageCode!
let language = locale.localizedString(forLanguageCode: code)!

print("\(language)")
// Prints "English" for locale en_US, "français" for fr_FR
```

**Objective-C**

```objc
NSString* code = locale.languageCode;
NSString* language = [locale localizedStringForLanguageCode:code];

NSLog(@"%@",language);
// Prints "English" for locale en_US, "français" for fr_FR
```

You frequently use a locale in conjunction with a formatter. For example, the [`DateFormatter`](dateformatter.md) class has a [`locale`](dateformatter/locale.md) property that ensures dates are converted to strings that match the user’s expectations about date formatting. By default, this property indicates the user’s current locale, which is usually the behavior you want, but you can instead set it to another locale instance to obtain a different output. See [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i) for more information about working with formatters.

[`NSLocale`](nslocale.md) is *toll-free bridged* with its Core Foundation counterpart, [`CFLocale`](../corefoundation/cflocale.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`Locale`](locale.md) structure, which bridges to the [`NSLocale`](nslocale.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Initializing a Locale

- [`init(localeIdentifier:)`](nslocale/init(localeidentifier_)~e2a442.md) — Initializes a locale using a given locale identifier.
- [`init(coder:)`](nslocale/init(coder_)~4dd5ba.md) — Returns a locale initialized from data in the given unarchiver.

### Getting the User’s Locale

- [`autoupdatingCurrent`](nslocale/autoupdatingcurrent.md) — A locale which tracks the user’s current preferences.
- [`current`](nslocale/current.md) — A locale that represents the user’s region settings at the time the property is read.
- [`currentLocaleDidChangeNotification`](nslocale/currentlocaledidchangenotification.md) — A notification that indicates that the user’s locale changed.
- [`system`](nslocale/system.md) — A locale representing the generic root values with little localization.

### Getting Known Identifiers and Codes

- [`availableLocaleIdentifiers`](nslocale/availablelocaleidentifiers.md) — The list of locale identifiers available on the system.
- [`isoCountryCodes`](nslocale/isocountrycodes.md) — The list of known country or region codes.
- [`isoLanguageCodes`](nslocale/isolanguagecodes.md) — The list of known language codes.
- [`isoCurrencyCodes`](nslocale/isocurrencycodes.md) — The list of known currency codes.
- [`commonISOCurrencyCodes`](nslocale/commonisocurrencycodes.md) — A list of commonly encountered currency codes.

### Converting Between Identifiers

- [`canonicalLocaleIdentifier(from:)`](nslocale/canonicallocaleidentifier(from_)~45db72.md) — Returns the canonical identifier for a given locale identification string.
- [`components(fromLocaleIdentifier:)`](nslocale/components(fromlocaleidentifier_)~6a7144.md) — Returns a dictionary that is the result of parsing a locale ID.
- [`localeIdentifier(fromComponents:)`](nslocale/localeidentifier(fromcomponents_)~816667.md) — Returns a locale identifier from the components specified in a given dictionary.
- [`canonicalLanguageIdentifier(from:)`](nslocale/canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`localeIdentifier(fromWindowsLocaleCode:)`](nslocale/localeidentifier(fromwindowslocalecode_)~c14f64.md) — Returns a locale identifier from a Windows locale code.
- [`windowsLocaleCode(fromLocaleIdentifier:)`](nslocale/windowslocalecode(fromlocaleidentifier_)~89c109.md) — Returns a Window locale code from the locale identifier.

### Getting Information About a Locale

- [`localeIdentifier`](nslocale/localeidentifier.md) — The identifier for the locale.
- [`countryCode`](nslocale/countrycode.md) — The country or region code for the locale. *(deprecated)*
- [`languageCode`](nslocale/languagecode.md) — The language code for the locale.
- [`scriptCode`](nslocale/scriptcode.md) — The script code for the locale.
- [`variantCode`](nslocale/variantcode.md) — The variant code for the locale.
- [`exemplarCharacterSet`](nslocale/exemplarcharacterset.md) — The exemplar character set for the locale.
- [`collationIdentifier`](nslocale/collationidentifier.md) — The collation identifier for the locale.
- [`collatorIdentifier`](nslocale/collatoridentifier.md) — The collator identifier for the locale.
- [`usesMetricSystem`](nslocale/usesmetricsystem.md) — A Boolean value that indicates whether the locale uses the metric system.
- [`decimalSeparator`](nslocale/decimalseparator.md) — The decimal separator for the locale.
- [`groupingSeparator`](nslocale/groupingseparator.md) — The grouping separator for the locale.
- [`currencyCode`](nslocale/currencycode.md) — The currency code for the locale.
- [`currencySymbol`](nslocale/currencysymbol.md) — The currency symbol for the locale.
- [`calendarIdentifier`](nslocale/calendaridentifier.md) — The calendar identifier for the locale.
- [`quotationBeginDelimiter`](nslocale/quotationbegindelimiter.md) — The begin quotation symbol for the locale.
- [`quotationEndDelimiter`](nslocale/quotationenddelimiter.md) — The end quotation symbol for the locale.
- [`alternateQuotationBeginDelimiter`](nslocale/alternatequotationbegindelimiter.md) — The alternate begin quotation symbol for the locale.
- [`alternateQuotationEndDelimiter`](nslocale/alternatequotationenddelimiter.md) — The alternate end quotation symbol for the locale.

### Getting Display Information About a Locale

- [`localizedString(forLocaleIdentifier:)`](nslocale/localizedstring(forlocaleidentifier_)~ad6231.md) — Returns the localized string for the specified locale identifier.
- [`localizedString(forCountryCode:)`](nslocale/localizedstring(forcountrycode_)~d60e37.md) — Returns the localized string for a country or region code.
- [`localizedString(forLanguageCode:)`](nslocale/localizedstring(forlanguagecode_)~ae7de2.md) — Returns the localized string for the specified language code.
- [`localizedString(forScriptCode:)`](nslocale/localizedstring(forscriptcode_)~de3e5c.md) — Returns the localized string for the specified script code.
- [`localizedString(forVariantCode:)`](nslocale/localizedstring(forvariantcode_)~ba7391.md) — Returns the localized string for the specified variant code.
- [`localizedString(forCollationIdentifier:)`](nslocale/localizedstring(forcollationidentifier_)~06f0b6.md) — Returns the localized string for the specified collation identifier.
- [`localizedString(forCollatorIdentifier:)`](nslocale/localizedstring(forcollatoridentifier_)~4135b7.md) — Returns the localized string for the specified collator identifier.
- [`localizedString(forCurrencyCode:)`](nslocale/localizedstring(forcurrencycode_)~195016.md) — Returns the localized string for the specified currency code.
- [`localizedString(forCalendarIdentifier:)`](nslocale/localizedstring(forcalendaridentifier_)~be654c.md) — Returns the localized string for the specified calendar identifier.
- [Locale Calendar Identifiers](locale-calendar-identifiers.md) — The types of calendars.

### Accessing Locale Information by Key

- [`object(forKey:)`](nslocale/object(forkey_)~d522e8.md) — Returns the value of the component corresponding to the specified key.
- [`displayName(forKey:value:)`](nslocale/displayname(forkey_value_)~d8c370.md) — Returns the display name for the given locale component value.
- [`NSLocale.Key`](nslocale/key.md) — The keys used to access components of a locale.

### Getting the User’s Preferred Languages

- [`preferredLanguages`](nslocale/preferredlanguages.md) — An ordered list of the user’s preferred languages.

### Getting Line and Character Direction for a Language

- [`characterDirection(forLanguage:)`](nslocale/characterdirection(forlanguage_)~25cc02.md) — Returns the direction of the sequence of characters in a line for the specified ISO language code.
- [`lineDirection(forLanguage:)`](nslocale/linedirection(forlanguage_)~789d1e.md) — Returns the direction of the sequence of lines for the specified ISO language code.
- [`NSLocale.LanguageDirection`](nslocale/languagedirection.md) — The directions that a language may take across a page of text.

### Instance Properties

- [`languageIdentifier`](nslocale/languageidentifier.md) — Returns the identifier for the language part of the locale. For example, returns “en-US” for “en_US@rg=gbzzzz”  locale.
- [`regionCode`](nslocale/regioncode.md) — Returns the region code of the locale. If the `rg` subtag is present, the value of the subtag will be used. For example,  returns “GB” for “en_US@rg=gbzzzz” locale. If the `localeIdentifier` doesn’t contain a region, returns `nil`.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [Internationalization and Localization Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPInternational/Introduction/Introduction.html#//apple_ref/doc/uid/10000171i)
- [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)
