export function checkbox(checked: boolean | 'mixed') {
    return {
        role: 'checkbox',
        'aria-checked': checked,
        tone: checked ? 'accent' : 'neutral',
        icon:
            checked === 'mixed'
                ? 'icon-[lucide--square-minus]'
                : checked
                  ? 'icon-[lucide--square-check]'
                  : 'icon-[lucide--square]',
    } as const;
}
