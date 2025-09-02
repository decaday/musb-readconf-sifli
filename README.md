# musb-readconf for SiFli sf32 chips

Read the ip config from registers.

**See [musb-readconf](https://github.com/decaday/musb/tree/master/musb-readconf) and [sifli-rs](https://github.com/OpenSiFli/sifli-rs/) for more.**



### SF32LB52x:

```
[INFO ] Reading MUSB IP Core Configuration...
[TRACE] INDEX addr: 0x0x5004700e
[INFO ] --- MUSB Core Configuration ---
[INFO ] Core Configuration (from CONFIGDATA):
[INFO ]   - Automatic Bulk Packet Amalgamation (MPRxE): true
[INFO ]   - Automatic Bulk Packet Splitting (MPTxE): true
[INFO ]   - Endianness: Little Endian
[INFO ]   - High-Bandwidth Rx ISO Endpoint Support (HBRxE): true
[INFO ]   - High-Bandwidth Tx ISO Endpoint Support (HBTxE): true
[INFO ]   - FIFO Sizing: Static
[INFO ]   - Connection Type: Soft Connect/Disconnect
[INFO ]   - UTMI+ Data Width: Bit8
[INFO ] Endpoint FIFO Configuration (from FIFOSIZE):
[INFO ]   - Endpoint 1: TX FIFO = 64 bytes, RX FIFO = (Shared with TX)
[INFO ]   - Endpoint 2: TX FIFO = (Not configured), RX FIFO = 64 bytes
[INFO ]   - Endpoint 3: TX FIFO = (Not configured), RX FIFO = 64 bytes
[INFO ]   - Endpoint 4: TX FIFO = (Not configured), RX FIFO = 64 bytes
[INFO ]   - Endpoint 5: TX FIFO = 64 bytes, RX FIFO = (Not configured)
[INFO ]   - Endpoint 6: TX FIFO = 64 bytes, RX FIFO = (Not configured)
[INFO ]   - Endpoint 7: TX FIFO = 64 bytes, RX FIFO = (Not configured)
[INFO ] Endpoint Configuration (from EPINFO):
[INFO ]   - Implemented TX Endpoints: 7
[INFO ]   - Implemented RX Endpoints: 7
[INFO ] RAM and DMA Configuration (from RAMINFO):
[INFO ]   - Implemented DMA Channels: 7
[INFO ]   - RAM Address Bus Width: 8 bits
[INFO ] Timing and Delay Configuration (from LINKINFO):
[INFO ]   - Connection Wait Time (WTCON): 5 (~2.6664999 us)
[INFO ]   - ID Reading Wait Time (WTID): 12 (~52.428 ms)
[INFO ] VBUS Pulsing Charge Duration (VPLEN):
[INFO ]   - Value: 60 (~32.766003 ms)
[INFO ] End-of-Frame (EOF) Gap Configuration:
[INFO ]   - High-Speed (HS_EOF1): 128 (~17.0624 us)
[INFO ]   - Full-Speed (FS_EOF1): 119 (~63.462696 us)
[INFO ]   - Low-Speed (LS_EOF1): 114 (~121.638 us)
[INFO ] --- End of Configuration ---
[INFO ] Configuration reading complete. Starting LED blinky loop.
```

