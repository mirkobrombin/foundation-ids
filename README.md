# ids

Identifiers whose order is that of the time, and random ones, for Foundation programs: ULID, KSUID, TypeID,
Snowflake and NanoID.

| Kind | Looks like | Holds |
| --- | --- | --- |
| `NewULID` | `01ARZ3NDEKTSV4RRFFQ69G5FAV` | 48 bits of time, 80 random ones |
| `NewKSUID` | `0ujtsYcgvSTl8PAuAdqWYSMnLOv` | 32 bits of time in seconds, 128 random ones |
| `NewTypeID` | `user_01h455vb4pex5vsknk084sn02q` | what it is for, and a UUID of version 7 |
| `NewSnowflakes` | `1541815603606036480` | 41 bits of time, the maker and a count |
| `Nano` | `V1StGXR8_Z5jdHi6B-myT` | random signs only |

- `ParseULID`, `ParseKSUID` and `ParseTypeID` read them, and `Time` tells when one was made.
- `NewULIDs` starts a row in which each identifier comes after the one before, even within the same moment.
- `NewSnowflakes` takes the number of the maker and the start of the time. Its `Read` takes numbers apart.
- `ULID.UUID` and `FromUUID` keep an identifier as a UUID, and `Typed` gives a type to a UUID that is there.
- `NanoOf` takes characters of your own, each as likely as the others.

UUIDs themselves are part of the language. All but the last kind tell when they were made, and a Snowflake is easy
to guess: use `Nano` for secrets such as links to reset a password.

## Use

```
dependency ids ^0.1.0 registry foundation
```

```foundation
import ids

fn nameOfOrder() String {
    ids.NewULID().String()
}

// Tells whether a text names a user, and not an order.
fn isUser(value String) bool {
    const id = ids.ParseTypeID(value) else {
        return false
    }
    id.Prefix == "user"
}
```

The tests read identifiers of the Rust crates [ulid](https://crates.io/crates/ulid) and
[svix-ksuid](https://crates.io/crates/svix-ksuid), which `gen` prints, and those of the
[TypeID specification](https://github.com/jetify-com/typeid).

## License

MIT OR Apache-2.0.
