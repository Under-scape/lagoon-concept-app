import { Routes } from '@angular/router';
import { Room } from './pages/room/room';
import { Login } from './pages/login/login';
import { notAuthGuard } from './guards/not-auth-guard';
import { AuthGuard } from './guards/auth-guard';

export const routes: Routes = [
    {
        path: '',
        component: Room,
        canActivate: [AuthGuard]
    },
    {
        path: 'login',
        component: Login,
        canActivate: [notAuthGuard]
    }
];
