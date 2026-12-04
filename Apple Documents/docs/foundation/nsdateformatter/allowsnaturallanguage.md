---
title: "allowsNaturalLanguage"
path: /documentation/foundation/nsdateformatter/allowsnaturallanguage
url: https://developer.apple.com/documentation/foundation/nsdateformatter/allowsnaturallanguage
kind: method
module: Foundation
platforms: "macOS 10.4+ (deprecated 10.9)"
---

# allowsNaturalLanguage

*Instance Method*

Returns a Boolean value that indicates whether the receiver attempts to process dates entered as a vernacular string.

**Availability:** macOS 10.4+ (deprecated 10.9)

```occ
- (BOOL) allowsNaturalLanguage;
```

## Return Value

[`true`](../../swift/true.md) if the receiver attempts to process dates entered as a vernacular string (“today,” “next week,” “dinner time,” and so on), otherwise [`false`](../../swift/false.md).

## Discussion

Natural-language processing supports only a limited set of colloquial phrases, primarily in English. It may give unexpected results, and its use is strongly discouraged.

### Special Considerations

This method is for use with formatters using `NSDateFormatterBehavior10_0` behavior.

## See Also

### Managing Natural Language Support

- [`isLenient`](../dateformatter/islenient.md) — A Boolean value that indicates whether the receiver uses heuristics when parsing a string.
- [`doesRelativeDateFormatting`](../dateformatter/doesrelativedateformatting.md) — A Boolean value that indicates whether the receiver uses phrases such as “today” and “tomorrow” for the date component.
