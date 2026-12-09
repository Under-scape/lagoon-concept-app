import { Component, inject, signal } from '@angular/core';
import { Api } from '../../services/api';
import { HttpErrorResponse } from '@angular/common/http';
import { CookieService } from 'ngx-cookie-service';
import { Router } from '@angular/router';
import { EventService } from '../../services/event';

@Component({
    imports: [],
    selector: 'app-login',
    styleUrl: './login.scss',
    templateUrl: './login.html'
})
export class Login {

    private readonly apiService = inject(Api);
    private readonly cookieService = inject(CookieService);
    private readonly router = inject(Router);
    public readonly eventService = inject(EventService);

    id = signal("");
    password = signal("");
    on_login = signal(false);
    error = signal("");

    updateId(event: Event) {
        this.id.set((event.target as HTMLInputElement).value);
    }
    updatePassword(event: Event) {
        this.password.set((event.target as HTMLInputElement).value);
    }

    
    ngOnInit(): void {
        this.eventService.load();
    }

    ngOnDestroy(): void {
        this.eventService.unload();
    }
    
    async login() {
        this.on_login.set(true);
        try {
            const r = await this.apiService.login(this.id(), this.password());
            this.cookieService.set('jwt', r.data!.jwt, {expires: 1, path: '/', secure: true, sameSite: 'Lax'});
            this.error.set('');
            this.router.navigateByUrl('/');
        } catch (error) {
            if (error instanceof HttpErrorResponse) {
                this.error.set(error.error.message);
            }
        }
        this.on_login.set(false);
    }
}
