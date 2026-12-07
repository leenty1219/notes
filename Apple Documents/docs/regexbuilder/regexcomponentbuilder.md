---
title: "RegexComponentBuilder"
path: /documentation/regexbuilder/regexcomponentbuilder
url: https://developer.apple.com/documentation/regexbuilder/regexcomponentbuilder
kind: enum
module: RegexBuilder
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# RegexComponentBuilder

*Enumeration*

A custom parameter attribute that constructs regular expressions from closures.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@resultBuilder enum RegexComponentBuilder
```

## Overview

You typically see `RegexComponentBuilder` as a parameter attribute for `Regex`- or `RegexComponent`-producing closure parameters, allowing those closures to combine multiple regular expression components. Type initializers and string algorithm methods in the RegexBuilder framework include a builder closure parameter, so that you can use regular expression components together.

## Topics

### Type Methods

- [`buildBlock()`](regexcomponentbuilder/buildblock().md)
- [`buildExpression(_:)`](regexcomponentbuilder/buildexpression(__)~e4634c.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-1l3rg~80d5b1.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-4at76~147697.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-4hn5e~fc764f.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-59bdi~6ac0ce.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-6pyeu~1c9aa8.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-75sld~155469.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-79ri4~cd6e06.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-8v501~b729f1.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-9xvwl~afb2a1.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-c1mb~b68991.md)
- [`buildLimitedAvailability(_:)`](regexcomponentbuilder/buildlimitedavailability(__)-d693~5e87e3.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-14sjx~f2d11b.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-1kun5~ee4b86.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-1l56o~fac76f.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-1mvah~6bfd90.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-1qjvk~9abeb6.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-2hd06~f5e1b5.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-2nr1l~380e1f.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-2p8bg~caf3f7.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-2qewj~259c62.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-2r4ca~ef3e33.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-2rw87~9aeb13.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-2v43k~bf01b2.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-302jc~a46e6c.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-31uif~91cd73.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-34auc~8a2ff2.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3cwue~03cfd3.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3d4xq~5a1362.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3fe4r~b9cf78.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3iyin~a68fb1.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3m9by~7063ea.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3qdzk~65ac5f.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3r0w~c99116.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3rw1u~3e111b.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3uzf8~557844.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-3vbfl~0adea9.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-439as~c500e9.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-48ufn~3bf586.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-49qyb~d746ac.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-4ej74~ea18e5.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-4ev8q~b5a630.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-4htjq~34fb78.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-4qcho~8caa61.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-4tecz~eb80e5.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-4vll5~f94fdf.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-4w1nu~2a20da.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-560og~767b6f.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-5613o~828860.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-5l4bx~9b9cef.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6ayyo~3835f7.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6j8dc~b3ee05.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6jekf~935be2.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6nfqh~dd36b4.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6qrtp~951ac6.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6u75f~e7fdd9.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6vgmh~77c5fe.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-6wei8~02b0e0.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-78luz~b39c6d.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-7oi4x~7301d0.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-8nuq5~1c7623.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-8o64q~5f8d2c.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-8t85z~8231ae.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-90brb~fd766c.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-92aur~dbd1be.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-94cff~21cbf2.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-95d7s~9e31c9.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-9d7nj~183ee1.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-9dfaj~3fad47.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-9fl4~6d8104.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-9lklo~5389db.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-9ne33~f4be71.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-9upqy~d30aa9.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-dzro~b5589a.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-fss2~eb24a5.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-k1e8~6d5486.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-krsh~44b156.md)
- [`buildPartialBlock(accumulated:next:)`](regexcomponentbuilder/buildpartialblock(accumulated_next_)-oglj~4c03e5.md)
- [`buildPartialBlock(first:)`](regexcomponentbuilder/buildpartialblock(first_)~248f15.md)

## See Also

### Builders

- [`AlternationBuilder`](alternationbuilder.md) — A custom parameter attribute that constructs regular expression alternations from closures.
