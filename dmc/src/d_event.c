#include "d_event.h"

void D_InitJoystickEvent(event_t *event, int buttons, int x, int y,
                         int strafe, int look)
{
    event->type = ev_joystick;
    event->data1 = buttons;
    event->data2 = x;
    event->data3 = y;
    event->data4 = strafe;
    event->data5 = look;
}

void D_PostJoystickEvent(int buttons, int x, int y, int strafe, int look)
{
    event_t event;

    D_InitJoystickEvent(&event, buttons, x, y, strafe, look);
    D_PostEvent(&event);
}

void D_InitQuitEvent(event_t *event)
{
    event->type = ev_quit;
}

void D_PostQuitEvent(void)
{
    event_t event;

    D_InitQuitEvent(&event);
    D_PostEvent(&event);
}

void D_InitKeyDownEvent(event_t *event, int key, int localized_key, int typed_char)
{
    event->type = ev_keydown;
    event->data1 = key;
    event->data2 = localized_key;
    event->data3 = typed_char;
}

void D_PostKeyDownEvent(int key, int localized_key, int typed_char)
{
    event_t event;

    D_InitKeyDownEvent(&event, key, localized_key, typed_char);
    D_PostEvent(&event);
}

void D_InitKeyUpEvent(event_t *event, int key)
{
    event->type = ev_keyup;
    event->data1 = key;
    event->data2 = '\0';
    event->data3 = '\0';
}

void D_PostKeyUpEvent(int key)
{
    event_t event;

    D_InitKeyUpEvent(&event, key);
    D_PostEvent(&event);
}

void D_InitMouseEvent(event_t *event, int buttons, int x, int y)
{
    event->type = ev_mouse;
    event->data1 = buttons;
    event->data2 = x;
    event->data3 = y;
}

void D_PostMouseEvent(int buttons, int x, int y)
{
    event_t event;

    D_InitMouseEvent(&event, buttons, x, y);
    D_PostEvent(&event);
}
