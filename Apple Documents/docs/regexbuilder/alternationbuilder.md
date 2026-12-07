---
title: "AlternationBuilder"
path: /documentation/regexbuilder/alternationbuilder
url: https://developer.apple.com/documentation/regexbuilder/alternationbuilder
kind: struct
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AlternationBuilder

*Structure*

A custom parameter attribute that constructs regular expression alternations from closures.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder struct AlternationBuilder
```

## Overview

When you use a `ChoiceOf` initializer, the initializer’s closure parameter has an `AlternationBuilder` attribute, allowing you to provide multiple regular expression statements as alternatives.

## Topics

### Type Methods

- [`buildExpression(_:)`](alternationbuilder/buildexpression(__)~e4634c.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-1jq94~ad7801.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-1oadq~4a3122.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-1vk92~697024.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-20ao~2544c0.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-28nze~188c83.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-2afed~e9e6ac.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-2q3in~018710.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-2yatq~d31f71.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-30m9e~21ebeb.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3571v~a16a43.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-38zc3~d628da.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-39yml~e8f392.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3a1qj~c98c8c.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3ascd~b4ad50.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3b47j~f806e1.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3eldc~eaa32b.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3ibe4~09839f.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3nzbh~06001c.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3rkqj~363734.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-3wkc9~043f5d.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-42jgz~0c5af8.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-46i6m~87006e.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-4jwp3~69275a.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-4nz0t~5bf2c4.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-4q1xd~014d28.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-53xav~2ce9f2.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-576fa~bec1b5.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-57987~23c922.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-5afat~2af1d9.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-5fcrr~9d14af.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-5me97~ac4a07.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-5qva~2dcc78.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-5wwt0~5d92a6.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6074o~2e037f.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-653ta~0bb0ca.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6842g~b508a1.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6anqe~b101c4.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6hkv5~940146.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6nfpu~393b38.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6pfu4~2dfaf2.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6tz5g~4b1ab9.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6vjm9~b7cb76.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6vp0~dc762c.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6x6gg~6fc8d7.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-6yu9n~921e7d.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-70usl~b71854.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-71zj2~793981.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-7ihw4~b2a364.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-7jsg7~ad0e78.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-815py~e22b17.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-8a7vx~7e3bd4.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-8dd0v~4d2048.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-8e0ap~14fc83.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-8pz3c~6e932a.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-90yht~d384b6.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-9f39x~3cbe30.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-9g62e~48f8e1.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-9k7s0~77c7ac.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-9op0h~a5b6ca.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-9s1co~44e615.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-b6ks~7071a6.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-klfl~722a5a.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-o7ny~56308f.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-q4oo~5e425a.md)
- [`buildPartialBlock(accumulated:next:)`](alternationbuilder/buildpartialblock(accumulated_next_)-toh7~ca4bc2.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-1kh7h~ce70de.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-271vl~9b03a7.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-3f6z3~ee6a1c.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-520tx~d5ddb1.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-5qbok~46e4d5.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-63ah5~5010f4.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-6mjz0~5f8d9d.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-6vt65~22c389.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-7jdle~9787f1.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-c2a6~032214.md)
- [`buildPartialBlock(first:)`](alternationbuilder/buildpartialblock(first_)-uy7q~f1f42e.md)

## See Also

### Builders

- [`RegexComponentBuilder`](regexcomponentbuilder.md) — A custom parameter attribute that constructs regular expressions from closures.
