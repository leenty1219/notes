---
title: "title"
path: /documentation/backgroundtasks/bgcontinuedprocessingtask/title
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtask/title
kind: property
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# title

*Instance Property*

The localized title displayed to a person.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var title: String { get }
```

## Discussion

Define the value of this property as a parameter to the request initializer:  [`init(identifier:title:subtitle:)`](../bgcontinuedprocessingtaskrequest/init(identifier_title_subtitle_)~a6290c.md). After that, this property is read only, however you can update the title by calling [`updateTitle(_:subtitle:)`](updatetitle(__subtitle_)~b7d4d6.md).

## See Also

### Titling the task

- [`subtitle`](subtitle.md) — The localized subtitle displayed to a person.
- [`updateTitle(_:subtitle:)`](updatetitle(__subtitle_)~b7d4d6.md) — Update the task title and subtitle that the system displays to a person.
