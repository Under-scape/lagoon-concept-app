import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';
import { Api } from '../services/api';
import { CookieService } from 'ngx-cookie-service';

export const notAuthGuard: CanActivateFn = async (route, state) => {
    const api = inject(Api);
    const cookies = inject(CookieService);
    const router = inject(Router);

    const jwt = cookies.get('jwt');

    if (jwt == '') {
        return true;
    }

    try {
        api.jwt = jwt;
        await api.get_me();
        return router.navigateByUrl('/');
    } catch (error) {
        cookies.delete('jwt');
        return true;
    }
};
