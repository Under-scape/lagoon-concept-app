import { afterNextRender, DestroyRef, Directive, ElementRef, inject } from '@angular/core';

@Directive({ selector: '[appScrollOnOverflow]' })
export class ScrollOnOverflow {
    private readonly element: HTMLElement = inject(ElementRef).nativeElement;

    constructor() {
        const destroyRef = inject(DestroyRef);

        afterNextRender(() => {
            const resize = new ResizeObserver(() => this.update());
            const mutation = new MutationObserver(() => this.update());
            resize.observe(this.element);
            mutation.observe(this.element, { childList: true, subtree: true });

            destroyRef.onDestroy(() => {
                resize.disconnect();
                mutation.disconnect();
            });
        });
    }

    public update() {
        this.element.classList.remove('scroll');
        const overflows = this.element.scrollHeight > this.element.clientHeight;
        this.element.classList.toggle('scroll', overflows);
    }
}
