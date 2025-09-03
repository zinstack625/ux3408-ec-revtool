a rust tool to poke at whatever EC asus put in the ux3408qa/ra(?) (based on it8987-qcom-tool)

## Discoveries:
### Registers
- eccw (0x02, 0x81, ??) relates to some display power state?
  Theory: writing 0 is performed when screen turns off and 1 -- when on. Not really sure. Toggling between those also resets keyboard backlight.
- eccw (0x02, 0x82, ??) relates to keyboard brightness. doesn't seem to do anything though (see notes)
- eccw (0x02, 0x84, ??) is low power state. writing 0x01 is low power state entry and 0x00 is power state exit. should probably be performed for suspend.
- eccw (0x02, 0x85, ??) is commented in acpi as related to s0ix. Didn't notice anything changing with it though. might be required to be toggled after resume from suspend
- eccw (0x02, 0x86, ??) is commented in acpi as related to something something fan hibernate. whatever that is, it does not stop the fan. It is being written to on "ec enable/disable functionalities" whatever that is too.
- eccw (0x02, 0x87, ??) ec enable/disable functionalities. idk
- ecwb (0xc6 0x10 0xc5) make 1 fan go brrr and ecwb (0xc6 0x10 0x85) stops the brrr
- 0xc4 0x4f is the head of the event queue. writing 0x00 to it advances the queue

## Events
- 0xd3 seems to be fn pressed down
- 0xd4 seems to be fn released
- 0xfa and 0xfb are thermal related it seems

## Notes
* Keyboard backlight is definitely controlled through EC. On ASUS this is typically method id 50021, which is present, and seems like a thing to control keyboard brightness. Existing WMI implementations of leds in linux are doing exactly that, and writing a byte to eccw (0x2, 0x82, ??) should be enough to control keyboard brightness. This however does not seem to be doing much. Without some previous whatevers 
