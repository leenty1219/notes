---
title: "Undefined Components"
path: /documentation/foundation/1430344-undefined-components
url: https://developer.apple.com/documentation/foundation/1430344-undefined-components
kind: collectionGroup
module: Foundation
---

# Undefined Components

*API Collection*

Constants that denote that the value of a date component is undefined.

## Overview

For example, when an [`NSDateComponents`](nsdatecomponents.md) object is created as the result of calculating the distance in time between two dates represented by a particular calendar, the value for the [`weekOfYear`](nscalendar/unit/weekofyear.md) component would be set to [`NSDateComponentUndefined`](nsdatecomponentundefined.md).

## Topics

### Constants

- [`NSDateComponentUndefined`](nsdatecomponentundefined.md) — Specifies a date component without a value.
- [`NSUndefinedDateComponent`](nsundefineddatecomponent.md) — Specifies a date component without a value. *(deprecated)*

## See Also

### Validating a Date

- [`isValidDate`](nsdatecomponents/isvaliddate.md) — A Boolean value that indicates whether the current combination of properties represents a date which exists in the current calendar.
- [`isValidDate(in:)`](nsdatecomponents/isvaliddate(in_)~d37650.md) — Returns a Boolean value that indicates whether the current combination of properties represents a date which exists in the specified calendar.
- [`date`](nsdatecomponents/date.md) — The date calculated from the current components using the stored calendar.
