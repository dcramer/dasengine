(() => {
    const names = 'PadA PadB PadX PadY LeftBumper RightBumper LeftTrigger RightTrigger PadView PadMenu LeftStick RightStick PadUp PadDown PadLeft PadRight'.split(' ');
    const sides = { StickLeft: [0, -1], StickRight: [0, 1], StickUp: [1, -1], StickDown: [1, 1], LookLeft: [2, -1], LookRight: [2, 1], LookUp: [3, -1], LookDown: [3, 1] };
    const pad = { connected: true, axes: [0, 0, 0, 0], buttons: names.map(() => ({ pressed: false, value: 0 })) };
    for (const word of WHAT.split(' ').filter(Boolean)) {
        const [name, far] = [word.split('=')[0], +(word.split('=')[1] ?? 1)];
        if (sides[name]) pad.axes[sides[name][0]] = sides[name][1] * far;
        else if (names.includes(name)) pad.buttons[names.indexOf(name)] = { pressed: far > 0.5, value: far };
        else throw new Error(name + ' is not on a gamepad');
    }
    const first = !window.dasPad;
    window.dasPad = pad;
    navigator.getGamepads = () => [window.dasPad, null, null, null];
    if (first) window.dispatchEvent(new Event('gamepadconnected'));
})()
