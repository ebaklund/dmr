#include <assert.h>

#include "d_event.h"
#include "i_joystick.h"

void D_PostEvent(event_t *event)
{
    (void) event;
}

static void joystick_event_preserves_buttons_and_axes(void)
{
    const int buttons = (1 << NUM_VIRTUAL_BUTTONS) - 1;
    event_t event;

    event.type = ev_joystick;
    event.data1 = buttons >> 1;
    event.data2 = -12000;
    event.data3 = 14000;
    event.data4 = -16000;
    event.data5 = 18000;
    D_InitQuitEvent(&event);

    D_InitJoystickEvent(&event, buttons, 12000, -14000, 16000, -18000);

    assert(event.type == ev_joystick);
    assert(event.data1 == buttons);
    assert(event.data2 == 12000);
    assert(event.data3 == -14000);
    assert(event.data4 == 16000);
    assert(event.data5 == -18000);
}

int main(void)
{
    joystick_event_preserves_buttons_and_axes();
    return 0;
}
