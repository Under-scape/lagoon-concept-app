import { HttpClient } from '@angular/common/http';
import { inject, isDevMode, Service, signal } from '@angular/core';
import { firstValueFrom } from 'rxjs';

export type ClientState = {
    display_name: string,
    avatar: string,
    is_admin: boolean,
    uuid: string,
    muted: boolean,
    deafened: boolean,
    is_force_muted: boolean,
    is_force_deafened: boolean,
    producer_id?: string,
    producer_id_screen_share?: string
}
export type User = {id: string, display_name: string, avatar: string, is_admin: boolean};
export type RoomPlugin = {name: string, version: string, author: string, description?: string, client_script?: string};
export type Room = { clients: ClientState[], name: string, max_connected: number, plugins: RoomPlugin[] };

@Service()
export class Api {

    private readonly http = inject(HttpClient);
    public readonly api_url = isDevMode() ? 'http://localhost:3030/api' : '/api'

    public user = signal<User>({id: '', display_name: '', avatar: '', is_admin: false});
    public room = signal<Room>({clients: [], name: '', max_connected: 5, plugins: []});
    public jwt: string = '';

    public login(id: string, password: string): Promise<{status: number, data?: {jwt: string}, message?: string}> {
        return firstValueFrom<any>(
            this.http.post(this.api_url+'/login', {id, password})
        )
    }

    public get_me(): Promise<{data: User}> {
        return firstValueFrom<any>(
            this.http.get(this.api_url+'/users/me', {headers: {'X-JWT': this.jwt}})
        )
    }
    
    public get_room(): Promise<{data: Room}> {
        return firstValueFrom<any>(
            this.http.get(this.api_url+'/room', {headers: {'X-JWT': this.jwt}})
        )
    }
}