import { Component, inject } from '@angular/core';
import { ModalService } from '../../../services/modal';
import { ModalInput, ModalInputEvent } from '../../../../type';
import { MarkdownComponent } from 'ngx-markdown';

@Component({
    imports: [MarkdownComponent],
    selector: 'component-modal',
    styleUrl: './modal.scss',
    templateUrl: './modal.html',
})
export class Modal {
    public modalService = inject(ModalService);
    
    onInputChange(input: ModalInput, event: Event) {
        input.on_change?.(event as ModalInputEvent);
    }
}
