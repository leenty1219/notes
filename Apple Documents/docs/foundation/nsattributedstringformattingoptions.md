---
title: "NSAttributedStringFormattingOptions"
path: /documentation/foundation/nsattributedstringformattingoptions
url: https://developer.apple.com/documentation/foundation/nsattributedstringformattingoptions
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAttributedStringFormattingOptions

*Enumeration*

Options to use when creating an attributed string from a format string and variable list of arguments.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
enum NSAttributedStringFormattingOptions : NSUInteger;
```

## Topics

### Getting the formatting options

- [`NSAttributedStringFormattingApplyReplacementIndexAttribute`](nsattributedstringformattingoptions/nsattributedstringformattingapplyreplacementindexattribute.md) — An option to apply to the replaced portions of text in a format string.
- [`NSAttributedStringFormattingInsertArgumentAttributesWithoutMerging`](nsattributedstringformattingoptions/nsattributedstringformattinginsertargumentattributeswithoutmerging.md) — An option to replace the attributes in a substituted string with those of the provided attributed string.

## See Also

### Creating a formatted string

- [`initWithFormat:options:locale:`](nsattributedstring/initwithformat_options_locale_~37ca3b.md) — Initializes an attributed string by substituting arguments into a specially formatted string.
- [`initWithFormat:options:locale:arguments:`](nsattributedstring/initwithformat_options_locale_arguments_~d8b963.md) — Initializes an attributed string by substituting a list of function arguments into a specially formatted string.
- [`initWithFormat:options:locale:context:`](nsattributedstring/initwithformat_options_locale_context_~a336b9.md) — Initializes an attributed string by substituting arguments into a specially formatted string and applying additional contextual information.
- [`initWithFormat:options:locale:context:arguments:`](nsattributedstring/initwithformat_options_locale_context_arguments_~572d1b.md) — Initializes an attributed string by substituting a list of function arguments into a specially formatted string and applying additional contextual information.
- [`localizedAttributedStringWithFormat:`](nsattributedstring/localizedattributedstringwithformat_~c8d136.md) — Creates an attributed string by substituting arguments into a specially formatted string.
- [`localizedAttributedStringWithFormat:options:`](nsattributedstring/localizedattributedstringwithformat_options_~43d36b.md) — Creates an attributed string by substituting a list of function arguments into a specially formatted string.
- [`localizedAttributedStringWithFormat:context:`](nsattributedstring/localizedattributedstringwithformat_context_~d2a791.md) — Creates an attributed string by substituting arguments into a specially formatted string and applying additional contextual information.
- [`localizedAttributedStringWithFormat:options:context:`](nsattributedstring/localizedattributedstringwithformat_options_context_~d4fdb0.md) — Creates an attributed string by substituting a list of function arguments into a specially formatted string and applying additional contextual information.
