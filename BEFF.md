# lycoris — BEFF

> [!WARNING]
> I have only tested this on macOS, but the functionality / logic should remain the same no matter the OS.

Using **lycoris** for GTA 5 BEFF is practically 1:1 steps as using [Arcai Router](https://www.arcai.com/router/) for BEFF.

The only difference is you set your DNS to the DNS server lycoris runs rather than connecting to a custom hotspot.

## Setup

1. **Start lycoris** and note the **Local IP Address** on the setup screen.
2. **Configure console DNS** instead of joining an Arcai-managed hotspot/AP:
   - Open your console's network settings and switch DNS from **Automatic** to **Manual**.
   - Enter the lycoris DNS address(es) as Primary (and Secondary if provided), then save/test the connection.

## Running BEFF

Follow your normal Arcai Router BEFF steps and character/console roles (`C1` / `C2`):

So for example, at the point where you'd turn on the **Lock** feature via **Arcai** you'd turn on the lock feature via **lycoris**. It functions practically the same.
