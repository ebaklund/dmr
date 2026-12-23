#include "d_event.h"

void D_PostJoystickEvent(int buttons, int x, int y, int strafe, int look)
{
    event_t event;

    event.type = ev_joystick;
    event.data1 = buttons;
    event.data2 = x;
    event.data3 = y;
    event.data4 = strafe;
    event.data5 = look;
    D_PostEvent(&event);
}

void D_PostQuitEvent(void)
{
    event_t event;

    event.type = ev_quit;
    D_PostEvent(&event);
}
